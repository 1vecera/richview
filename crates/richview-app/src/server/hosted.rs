//! The machine-local operator actions. The public router never mounts these commands.
use super::AppState;
use crate::output::errln;
pub use crate::storage::HostedUsage;
use crate::storage::ReportKey;
use serde_json::{Value, json};

fn usage_workers() -> &'static std::sync::Arc<tokio::sync::Semaphore> {
    static WORKERS: std::sync::OnceLock<std::sync::Arc<tokio::sync::Semaphore>> =
        std::sync::OnceLock::new();
    WORKERS.get_or_init(|| std::sync::Arc::new(tokio::sync::Semaphore::new(2)))
}

/// Read one active member's organization usage, with bounded filesystem scans.
pub async fn account_usage(
    state: &AppState,
    principal: &crate::access::Principal,
    org: &str,
) -> Result<HostedUsage, String> {
    if !state.access.is_hosted() || !state.access.member_of(principal, org) {
        return Err("Organization is unavailable".into());
    }
    let permit = usage_workers()
        .clone()
        .try_acquire_owned()
        .map_err(|_| "Usage is busy; try again shortly")?;
    let storage = state.storage.clone();
    let org = org.to_owned();
    tokio::task::spawn_blocking(move || {
        // A disconnected browser must not free a slot while the scan still runs.
        let _permit = permit;
        storage.hosted_usage(&org)
    })
    .await
    .map_err(|_| "Usage worker failed".to_owned())?
}

/// The mail for an invitation: who invited the address to which organization or report.
pub(crate) fn invitation_mail(
    state: &AppState,
    view: &crate::access::InviteView,
    link: &str,
) -> crate::mail::Mail {
    use super::mail_texts::{self, Sender};
    let sender = Sender {
        name: &view.inviter_name,
        email: &view.inviter_email,
    };
    let invitation = &view.invitation;
    let (subject, body, html) = match (&invitation.role, &invitation.report) {
        (Some(role), _) => (
            mail_texts::invite_subject(&sender, &view.org_name),
            mail_texts::invite(&sender, &view.org_name, *role, link),
            mail_texts::invite_html(&sender, &view.org_name, *role, link),
        ),
        (None, report) => {
            let front = report
                .as_deref()
                .and_then(|key| state.storage.summary(key, None).ok().flatten())
                .map(|row| row["frontmatter"].clone())
                .unwrap_or_default();
            let text = |field: &str| front[field].as_str().unwrap_or_default().to_owned();
            let (title, description) = (text("title"), text("description"));
            let report = mail_texts::Shared {
                organization: &view.org_name,
                title: &title,
                description: &description,
                editor: invitation.report_role == Some(crate::access::ReportRole::Editor),
            };
            (
                mail_texts::share_subject(&sender, &title),
                mail_texts::share(&sender, &report, link),
                mail_texts::share_html(&sender, &report, link),
            )
        }
    };
    crate::mail::Mail {
        to: invitation.email.clone(),
        subject,
        body,
        html: Some(html),
    }
}

pub enum OperatorAction {
    ListOrgs,
    SetSuspended { org: String, suspended: bool },
    DeleteReport { org: String, slug: String },
    DisablePerson { person: String, disabled: bool },
    SetSignupsPaused { paused: bool },
    PendingLinks,
    DispatchManual { id: String },
    Summary,
}

#[derive(Debug)]
pub(crate) enum DeleteAccountError {
    NotFound,
    NeedsSuccessor,
    Failed(&'static str),
}

/// Permanently remove one person and every organization only they belong to. The detached task retains both
/// guards if the operator disconnects; a partial failure leaves the account disabled for retry.
pub(crate) async fn delete_account(
    state: &AppState,
    person: String,
    successors: std::collections::BTreeMap<String, String>,
) -> Result<Value, DeleteAccountError> {
    if !state.access.is_hosted() || !state.storage.is_hosted() {
        return Err(DeleteAccountError::Failed(
            "Operator actions require hosted mode",
        ));
    }
    let state = state.clone();
    tokio::spawn(async move {
        let publication = state.access.publication.clone().lock_owned().await;
        let privacy = state.access.mail_privacy.clone().lock_owned().await;
        if let Some(job) = state
            .access
            .pending_deletion_jobs()
            .into_iter()
            .find(|job| job.person == person)
        {
            state
                .access
                .record_deletion_issuance(&job.id)
                .map_err(|_| {
                    DeleteAccountError::Failed("Deletion audit is pending; retry later")
                })?;
        }
        let prepared = async {
            let target = state
                .access
                .operator_account_deletion(&person, &successors)
                .map_err(|error| match error {
                    crate::access::AccessError::NotFound => DeleteAccountError::NotFound,
                    crate::access::AccessError::Invalid(_) => DeleteAccountError::NeedsSuccessor,
                    _ => DeleteAccountError::Failed(
                        "Cannot inspect account for deletion; no action taken",
                    ),
                })?;
            let queue = state
                .access
                .mail_queue()
                .cloned()
                .ok_or(DeleteAccountError::Failed(
                    "Mail is unavailable; no action taken",
                ))?;
            tokio::time::timeout(std::time::Duration::from_secs(30), queue.flush())
                .await
                .map_err(|_| DeleteAccountError::Failed("Mail queue is busy; no action taken"))?
                .map_err(|_| {
                    DeleteAccountError::Failed("Mail queue is unavailable; no action taken")
                })?;
            Ok((target, queue))
        }
        .await;
        let audit_target = if crate::access::valid_hosted_person_id(&person) {
            &person
        } else {
            "[invalid id]"
        };
        state
            .access
            .audit_operator("operator.delete-account", audit_target, prepared.is_ok())
            .map_err(|_| {
                DeleteAccountError::Failed("Operator audit unavailable; no action taken")
            })?;
        let (target, queue) = prepared?;
        tokio::task::spawn_blocking(move || {
            let (_publication, _privacy) = (publication, privacy);
            let failed =
                || DeleteAccountError::Failed("Deletion may be partial; retry this person id");
            let current = state
                .access
                .operator_begin_account_deletion(&person, &successors)
                .map_err(|_| failed())?;
            if current.orgs != target.orgs || !current.email.eq_ignore_ascii_case(&target.email) {
                return Err(failed());
            }
            for org in &target.orgs {
                state
                    .storage
                    .delete_hosted_organization(org)
                    .map_err(|_| failed())?;
            }
            state
                .access
                .record_deletion_store(&person, crate::access::DeletionStore::Storage)
                .map_err(|_| failed())?;
            state
                .access
                .operator_purge_account_links(&target.email)
                .map_err(|_| failed())?;
            state
                .access
                .operator_purge_invitation_links(&current.invitations)
                .map_err(|_| failed())?;
            state
                .access
                .record_deletion_store(&person, crate::access::DeletionStore::Links)
                .map_err(|_| failed())?;
            queue.purge_address(&target.email).map_err(|_| failed())?;
            queue.purge_stale_links().map_err(|_| failed())?;
            queue
                .purge_invitations(&target.email, &current.invitations)
                .map_err(|_| failed())?;
            state
                .access
                .record_deletion_store(&person, crate::access::DeletionStore::Mail)
                .map_err(|_| failed())?;
            state
                .access
                .operator_finish_account_deletion(&person, &target, &successors)
                .map_err(|_| failed())?;
            Ok(json!({"person":person,"org":target.orgs.first(),"orgs":target.orgs,"deleted":true}))
        })
        .await
        .map_err(|_| DeleteAccountError::Failed("Deletion may be partial; retry this person id"))?
    })
    .await
    .map_err(|_| DeleteAccountError::Failed("Deletion may be partial; retry this person id"))?
}

/// Retry durable account erasures once. Each erasure takes the same locks and follows the same
/// storage and mail path as the operator action; failures leave the durable job pending.
pub(crate) async fn resume_deletion_jobs(state: &AppState) {
    for job in state.access.pending_data_deletion_jobs() {
        let publication = state.access.publication.clone().lock_owned().await;
        let privacy = state.access.mail_privacy.clone().lock_owned().await;
        let Some(queue) = state.access.mail_queue() else {
            continue;
        };
        if !matches!(
            tokio::time::timeout(std::time::Duration::from_secs(30), queue.flush()).await,
            Ok(Ok(()))
        ) {
            continue;
        }
        let access = state.access.clone();
        let storage = state.storage.clone();
        let result = tokio::task::spawn_blocking(move || {
            let (_publication, _privacy) = (publication, privacy);
            access.resume_data_deletion(&job.person, &storage)
        })
        .await;
        if !matches!(result, Ok(Ok(()))) {
            errln!("richview: data deletion remains pending");
        }
    }
    for job in state.access.pending_deletion_jobs() {
        if delete_account(state, job.person, job.successors)
            .await
            .is_err()
        {
            errln!("richview: account deletion remains pending");
        }
    }
}

/// The first tick is immediate, so a restart does not wait for the maintenance interval.
pub(crate) fn start_deletion_maintenance(state: AppState) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(60));
        loop {
            interval.tick().await;
            resume_deletion_jobs(&state).await;
        }
    })
}

#[cfg(test)]
mod deletion_job_tests {
    use super::*;
    use crate::{
        access::{Access, LinkPurpose, Principal},
        mail::{Mail, Outbox, Transport},
        storage::FsStorage,
    };
    use std::{
        collections::BTreeMap,
        future::Future,
        pin::Pin,
        sync::{
            Arc,
            atomic::{AtomicBool, AtomicUsize, Ordering},
        },
    };

    #[tokio::test]
    async fn deletion_status_bearer_is_refused_outside_its_own_job() {
        use crate::{access::Visibility, storage::StoredReport};
        use axum::{
            body::Body,
            http::{Request, StatusCode},
        };
        use tower::ServiceExt;

        let root = tempfile::tempdir().unwrap();
        let access = Access::open_hosted(root.path()).unwrap();
        for email in ["status-a@example.test", "status-b@example.test"] {
            let link = access
                .issue_link(email, LinkPurpose::Signup)
                .unwrap()
                .unwrap();
            access
                .complete_hosted_link(&link, "Person", "long enough password")
                .await
                .unwrap();
        }
        let (cookie_b, _) = access
            .sign_in("status-b@example.test", "long enough password")
            .unwrap();
        let person_b = match access.authenticate(None, Some(&cookie_b)) {
            Principal::User(user) => user,
            _ => panic!("expected a signed-in person"),
        };
        let org_b = access.organizations_for(&person_b.id)[0].id.clone();
        let storage = FsStorage::new(root.path()).unwrap().with_hosted(true);
        for (slug, visibility) in [
            ("public", Visibility::Public),
            ("private", Visibility::Private),
        ] {
            let key = format!("{org_b}/{slug}");
            access
                .claim(|| Principal::User(person_b.clone()), &key)
                .unwrap();
            access
                .set_acl_for_fixture(&key, visibility, vec![])
                .unwrap();
            storage
                .put_version(StoredReport {
                    slug: key,
                    version: "1.0.0".into(),
                    source: "# Test".into(),
                    report_folder: None,
                    html: "<html>test</html>".into(),
                    frontmatter: json!({}),
                    created_at: "now".into(),
                    styles: vec![],
                    data: BTreeMap::from([("data.csv".into(), "value\n1".into())]),
                    files: BTreeMap::new(),
                    content_sha256: String::new(),
                })
                .unwrap();
        }
        let state = AppState {
            storage,
            access: access.clone(),
            preview: None,
            public_origin: None,
            report_origin: None,
        };
        let report_app = super::super::build_report_app(state.clone());
        let app = super::super::build_app(state);
        let public = format!("/r/{org_b}/public");
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(public.as_str())
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        drop(response);

        let (cookie_a, _) = access
            .sign_in("status-a@example.test", "long enough password")
            .unwrap();
        let (proof_a, _) = access
            .sign_in("status-a@example.test", "long enough password")
            .unwrap();
        let person_a = match access.authenticate(None, Some(&cookie_a)) {
            Principal::User(user) => user,
            _ => panic!("expected a signed-in person"),
        };
        access
            .confirm_deletion_password(&cookie_a, &proof_a, &person_a.id)
            .unwrap();
        let plan = access.deletion_preflight(&person_a.id).unwrap();
        let token_a = access
            .begin_deletion_job(&cookie_a, plan["scope"].as_str().unwrap(), &BTreeMap::new())
            .unwrap();
        for scheme in ["bearer", "bEaReR"] {
            for separator in [" ", "  "] {
                for router in [app.clone(), report_app.clone()] {
                    for path in [public.as_str(), "/api/session"] {
                        let response = router
                            .clone()
                            .oneshot(
                                Request::builder()
                                    .uri(path)
                                    .header(
                                        "authorization",
                                        format!("{scheme}{separator}{token_a}"),
                                    )
                                    .header("cookie", format!("rv_session={cookie_b}"))
                                    .body(Body::empty())
                                    .unwrap(),
                            )
                            .await
                            .unwrap();
                        assert_eq!(
                            response.status(),
                            StatusCode::UNAUTHORIZED,
                            "{scheme} {path}"
                        );
                    }
                }
            }
        }
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(public.as_str())
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        drop(response);
        assert!(matches!(
            access.authenticate(Some(&token_a), None),
            Principal::DeletionStatus
        ));
        assert!(
            access
                .rights(&Principal::DeletionStatus, &format!("{org_b}/public"))
                .is_empty()
        );
        let cases = [
            ("GET", public.clone()),
            ("GET", format!("/r/{org_b}/private")),
            ("GET", format!("/r/{org_b}/public/download")),
            ("GET", format!("/r/{org_b}/public/v/1.0.0/files/data.csv")),
            ("GET", format!("/raw/{org_b}/public")),
            ("GET", format!("/api/reports/{org_b}/public/v/1.0.0")),
            ("GET", format!("/reports/{org_b}/public/edit")),
            ("POST", "/api/validate".into()),
            ("POST", "/api/check".into()),
            ("GET", "/api/account/data-deletion".into()),
        ];
        for (method, path) in cases {
            let response = app
                .clone()
                .oneshot(
                    Request::builder()
                        .method(method)
                        .uri(path.as_str())
                        .header("authorization", format!("Bearer {token_a}"))
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(
                response.status(),
                StatusCode::UNAUTHORIZED,
                "{method} {path}"
            );
        }
        let audit = std::fs::read_to_string(root.path().join(".access/audit-refused.log")).unwrap();
        assert!(audit.contains("account.deletion-status-denied"));
        assert!(!audit.contains(&token_a));
        let own = format!(
            "/api/account/deletion/status/{}",
            crate::access::digest(&token_a)
        );
        assert_eq!(
            app.clone()
                .oneshot(
                    Request::builder()
                        .uri(own.as_str())
                        .header("authorization", format!("bEaReR  {token_a}"))
                        .header("cookie", format!("rv_session={cookie_b}"))
                        .body(Body::empty())
                        .unwrap()
                )
                .await
                .unwrap()
                .status(),
            StatusCode::OK
        );
        assert_eq!(
            app.clone()
                .oneshot(
                    Request::builder()
                        .uri(own.as_str())
                        .header("authorization", format!("Bearer {token_a}"))
                        .body(Body::empty())
                        .unwrap()
                )
                .await
                .unwrap()
                .status(),
            StatusCode::OK
        );

        let (proof_b, _) = access
            .sign_in("status-b@example.test", "long enough password")
            .unwrap();
        access
            .confirm_deletion_password(&cookie_b, &proof_b, &person_b.id)
            .unwrap();
        let plan = access.deletion_preflight(&person_b.id).unwrap();
        let token_b = access
            .begin_deletion_job(&cookie_b, plan["scope"].as_str().unwrap(), &BTreeMap::new())
            .unwrap();
        let other = format!(
            "/api/account/deletion/status/{}",
            crate::access::digest(&token_b)
        );
        assert_eq!(
            app.clone()
                .oneshot(
                    Request::builder()
                        .uri(other.as_str())
                        .header("authorization", format!("Bearer {token_a}"))
                        .body(Body::empty())
                        .unwrap()
                )
                .await
                .unwrap()
                .status(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            app.oneshot(
                Request::builder()
                    .uri(other.as_str())
                    .header("authorization", format!("Bearer {token_b}"))
                    .body(Body::empty())
                    .unwrap()
            )
            .await
            .unwrap()
            .status(),
            StatusCode::OK
        );
    }

    struct FlakyPurge(AtomicBool);
    impl Transport for FlakyPurge {
        fn send<'a>(
            &'a self,
            _: &'a Mail,
        ) -> Pin<Box<dyn Future<Output = Result<(), ()>> + Send + 'a>> {
            Box::pin(async { Ok(()) })
        }
        fn purge_address(&self, _: &str) -> Result<(), String> {
            if self.0.swap(false, Ordering::SeqCst) {
                Err("synthetic mail failure".into())
            } else {
                Ok(())
            }
        }
    }

    struct DurableMail {
        attempts: AtomicUsize,
        fail: bool,
    }
    impl Transport for DurableMail {
        fn durable(&self) -> bool {
            true
        }
        fn send<'a>(
            &'a self,
            _: &'a Mail,
        ) -> Pin<Box<dyn Future<Output = Result<(), ()>> + Send + 'a>> {
            Box::pin(async move {
                self.attempts.fetch_add(1, Ordering::SeqCst);
                if self.fail { Err(()) } else { Ok(()) }
            })
        }
    }

    #[tokio::test]
    async fn deletion_prevents_failed_invitation_mail_replay_on_restart() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join(".access");
        std::fs::create_dir_all(&dir).unwrap();
        let at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let seed = json!({"schema":2,"tenancy":"hosted",
            "organizations":[{"id":"aaaa0001","name":"A","created":"now"}],
            "memberships":[{"person":"alice","org":"aaaa0001","role":"owner","created":"now"}],
            "users":[{"id":"alice","name":"Alice","email":"alice@example.test","created":"now","verified":"now"}],
            "sessions":[{"sha256":crate::access::digest("alice-session"),"csrf":"csrf","user":"alice","expires":at+3600,"verified_at":at}],
            "acls":{},"invitations":[{"id":"invite-a","org":"aaaa0001","email":"friend@example.test","role":"reader","inviter":"alice","created":at,"expires":at+3600}]});
        std::fs::write(dir.join("state.json"), serde_json::to_vec(&seed).unwrap()).unwrap();
        let access = Access::open_hosted(root.path()).unwrap();
        let sender = Arc::new(DurableMail {
            attempts: AtomicUsize::new(0),
            fail: true,
        });
        access.configure_mail(sender.clone(), 20, false).unwrap();
        let invitation = access.invitation_view("invite-a").unwrap().invitation;
        let token = access.issue_invitation_link(&invitation).unwrap().unwrap();
        let queue = access.mail_queue().unwrap().clone();
        queue
            .enqueue_link(
                Mail {
                    to: "friend@example.test".into(),
                    subject: "Invitation".into(),
                    body: "synthetic invitation".into(),
                    html: None,
                },
                token,
            )
            .await
            .unwrap();
        queue.flush().await.unwrap();
        assert_eq!(sender.attempts.load(Ordering::SeqCst), 1);
        let plan = access.deletion_preflight("alice").unwrap();
        access
            .begin_deletion_job(
                "alice-session",
                plan["scope"].as_str().unwrap(),
                &BTreeMap::new(),
            )
            .unwrap();
        queue.begin_shutdown();
        queue
            .finish_shutdown(tokio::time::Instant::now() + std::time::Duration::from_secs(5))
            .await;
        drop(queue);
        drop(access);
        let reopened = Access::reopen_hosted(root.path()).await;
        let replacement = Arc::new(DurableMail {
            attempts: AtomicUsize::new(0),
            fail: false,
        });
        reopened
            .configure_mail(replacement.clone(), 20, false)
            .unwrap();
        reopened.mail_queue().unwrap().flush().await.unwrap();
        assert_eq!(replacement.attempts.load(Ordering::SeqCst), 0);
        let state = AppState {
            storage: FsStorage::new(root.path()).unwrap().with_hosted(true),
            access: reopened.clone(),
            preview: None,
            public_origin: None,
            report_origin: None,
        };
        resume_deletion_jobs(&state).await;
        assert!(reopened.pending_deletion_jobs().is_empty());
        assert!(reopened.operator_pending_links().unwrap().is_empty());
    }

    #[tokio::test]
    async fn manual_deletion_verification_issues_its_one_hour_link_only_at_dispatch() {
        let root = tempfile::tempdir().unwrap();
        let access = Access::open_hosted(root.path()).unwrap();
        let link = access
            .issue_link("manual@example.test", LinkPurpose::Signup)
            .unwrap()
            .unwrap();
        access
            .complete_hosted_link(&link, "Person", "long enough password")
            .await
            .unwrap();
        let (session, _) = access
            .sign_in("manual@example.test", "long enough password")
            .unwrap();
        access
            .configure_mail(
                Arc::new(Outbox::open(&root.path().join("outbox")).unwrap()),
                20,
                true,
            )
            .unwrap();
        let queue = access.mail_queue().unwrap();
        queue
            .enqueue_manual_deletion_verification(
                "manual@example.test".into(),
                crate::access::digest(&session),
            )
            .await
            .unwrap();
        assert!(access.operator_pending_links().unwrap().is_empty());
        let request = queue.pending_manual().unwrap().pop().unwrap();
        let state = AppState {
            storage: FsStorage::new(root.path()).unwrap().with_hosted(true),
            access: access.clone(),
            preview: None,
            public_origin: Some("https://app.test".into()),
            report_origin: None,
        };
        let delivered = operator_action(&state, OperatorAction::DispatchManual { id: request.id })
            .await
            .unwrap();
        let token = delivered["body"]
            .as_str()
            .unwrap()
            .lines()
            .find_map(|line| line.strip_prefix("https://app.test/link/"))
            .unwrap();
        assert_eq!(
            access.inspect_link(token),
            Some(LinkPurpose::VerifyDeletion)
        );
        let links = access.operator_pending_links().unwrap();
        assert_eq!(
            links[0]["expires"].as_u64().unwrap() - links[0]["created"].as_u64().unwrap(),
            3600
        );
        access.confirm_deletion_email(&session, token).unwrap();
        assert!(access.confirm_deletion_email(&session, token).is_err());
    }

    #[tokio::test]
    async fn maintenance_retries_after_mail_is_unavailable() {
        let root = tempfile::tempdir().unwrap();
        let access = Access::open_hosted(root.path()).unwrap();
        let link = access
            .issue_link("retry@example.test", LinkPurpose::Signup)
            .unwrap()
            .unwrap();
        let person = access
            .complete_hosted_link(&link, "Retry", "long enough password")
            .await
            .unwrap();
        let org = access.organizations_for(&person.id)[0].id.clone();
        let (cookie, _) = access
            .sign_in("retry@example.test", "long enough password")
            .unwrap();
        let (proof, _) = access
            .sign_in("retry@example.test", "long enough password")
            .unwrap();
        access
            .confirm_deletion_password(&cookie, &proof, &person.id)
            .unwrap();
        let plan = access.deletion_preflight(&person.id).unwrap();
        let status_token = access
            .begin_deletion_job(&cookie, plan["scope"].as_str().unwrap(), &BTreeMap::new())
            .unwrap();
        let state = AppState {
            storage: FsStorage::new(root.path()).unwrap().with_hosted(true),
            access: access.clone(),
            preview: None,
            public_origin: None,
            report_origin: None,
        };
        resume_deletion_jobs(&state).await;
        assert_eq!(access.pending_deletion_jobs().len(), 1);
        assert!(access.deletion_job_status(&status_token).is_some());
        assert!(matches!(
            access.authenticate(None, Some(&cookie)),
            Principal::Anonymous
        ));
        drop(state);
        drop(access);
        let access = Access::reopen_hosted(root.path()).await;
        assert!(access.deletion_job_status(&status_token).is_some());
        access
            .configure_mail(Arc::new(FlakyPurge(AtomicBool::new(true))), 20, true)
            .unwrap();
        let state = AppState {
            storage: FsStorage::new(root.path()).unwrap().with_hosted(true),
            access: access.clone(),
            preview: None,
            public_origin: None,
            report_origin: None,
        };
        std::fs::create_dir_all(root.path().join("orgs")).unwrap();
        let blocked = root.path().join("orgs").join(&org);
        std::fs::write(&blocked, b"synthetic storage failure").unwrap();
        resume_deletion_jobs(&state).await;
        assert_eq!(access.pending_deletion_jobs().len(), 1);
        assert!(access.deletion_job_status(&status_token).is_some());
        assert!(matches!(
            access.authenticate(None, Some(&cookie)),
            Principal::Anonymous
        ));
        std::fs::remove_file(blocked).unwrap();
        resume_deletion_jobs(&state).await;
        assert_eq!(
            access.deletion_job_status(&status_token).unwrap(),
            ["queued mail", "account state"]
        );
        drop(state);
        drop(access);
        let access = Access::reopen_hosted(root.path()).await;
        assert_eq!(
            access.deletion_job_status(&status_token).unwrap(),
            ["queued mail", "account state"]
        );
        access
            .configure_mail(Arc::new(FlakyPurge(AtomicBool::new(false))), 20, true)
            .unwrap();
        let state = AppState {
            storage: FsStorage::new(root.path()).unwrap().with_hosted(true),
            access: access.clone(),
            preview: None,
            public_origin: None,
            report_origin: None,
        };
        let worker = start_deletion_maintenance(state);
        tokio::time::timeout(std::time::Duration::from_secs(20), async {
            while !access.pending_deletion_jobs().is_empty() {
                tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            }
        })
        .await
        .unwrap();
        worker.abort();
        assert!(access.pending_deletion_jobs().is_empty());
        assert!(access.deletion_job_status(&status_token).is_none());
        assert!(
            access
                .sign_in("retry@example.test", "long enough password")
                .is_err()
        );
    }

    #[cfg(unix)]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn deletion_retries_manual_outbox_after_directory_sync_failure() {
        let root = tempfile::tempdir().unwrap();
        let access = Access::open_hosted(root.path()).unwrap();
        let link = access
            .issue_link("sync@example.test", LinkPurpose::Signup)
            .unwrap()
            .unwrap();
        let person = access
            .complete_hosted_link(&link, "Person", "long enough password")
            .await
            .unwrap();
        let (cookie, _) = access
            .sign_in("sync@example.test", "long enough password")
            .unwrap();
        let (proof, _) = access
            .sign_in("sync@example.test", "long enough password")
            .unwrap();
        access
            .confirm_deletion_password(&cookie, &proof, &person.id)
            .unwrap();
        let outbox = root.path().join("outbox");
        access
            .configure_mail(Arc::new(Outbox::open(&outbox).unwrap()), 20, true)
            .unwrap();
        access
            .mail_queue()
            .unwrap()
            .enqueue_manual(
                "sync@example.test".into(),
                crate::mail::ManualKind::Reset,
                true,
            )
            .await
            .unwrap();
        let plan = access.deletion_preflight(&person.id).unwrap();
        let token = access
            .begin_deletion_job(&cookie, plan["scope"].as_str().unwrap(), &BTreeMap::new())
            .unwrap();
        let state = AppState {
            storage: FsStorage::new(root.path()).unwrap().with_hosted(true),
            access: access.clone(),
            preview: None,
            public_origin: None,
            report_origin: None,
        };
        crate::test_points::fail_once("outbox.purge-sync", &outbox.to_string_lossy());
        resume_deletion_jobs(&state).await;
        assert_eq!(
            access.deletion_job_status(&token).unwrap(),
            ["queued mail", "account state"]
        );
        assert!(outbox.is_dir());
        assert!(std::fs::read_dir(&outbox).unwrap().next().is_none());
        resume_deletion_jobs(&state).await;
        assert!(access.pending_deletion_jobs().is_empty());
        assert!(access.user(&person.id).is_none());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn deletion_status_and_issuance_audits_survive_write_failure() {
        use axum::{
            body::Body,
            http::{Request, StatusCode},
        };
        use tower::ServiceExt;
        let root = tempfile::tempdir().unwrap();
        let access = Access::open_hosted(root.path()).unwrap();
        let link = access
            .issue_link("audit@example.test", LinkPurpose::Signup)
            .unwrap()
            .unwrap();
        let person = access
            .complete_hosted_link(&link, "Person", "long enough password")
            .await
            .unwrap();
        let (cookie, csrf) = access
            .sign_in("audit@example.test", "long enough password")
            .unwrap();
        let (proof, _) = access
            .sign_in("audit@example.test", "long enough password")
            .unwrap();
        access
            .confirm_deletion_password(&cookie, &proof, &person.id)
            .unwrap();
        access
            .configure_mail(
                Arc::new(Outbox::open(&root.path().join("outbox")).unwrap()),
                20,
                true,
            )
            .unwrap();
        let plan = access.deletion_preflight(&person.id).unwrap();
        let state = AppState {
            storage: FsStorage::new(root.path()).unwrap().with_hosted(true),
            access: access.clone(),
            preview: None,
            public_origin: None,
            report_origin: None,
        };
        let app = super::super::build_app(state.clone());
        let request = Request::builder()
            .method("POST")
            .uri("/api/account/deletion")
            .header("content-type", "application/json")
            .header("cookie", format!("rv_session={cookie}"))
            .header("x-richview-csrf", csrf)
            .body(Body::from(
                json!({"scope":plan["scope"],"confirm":true}).to_string(),
            ))
            .unwrap();
        let held = crate::test_points::hold("deletion.issue-audit", &person.id);
        let router = app.clone();
        let worker = tokio::spawn(async move { router.oneshot(request).await.unwrap() });
        held.reached();
        let audit = root.path().join(".access/audit.log");
        let backup = root.path().join(".access/audit-held.log");
        std::fs::rename(&audit, &backup).unwrap();
        std::fs::create_dir(&audit).unwrap();
        held.release();
        let response = worker.await.unwrap();
        assert_eq!(response.status(), StatusCode::ACCEPTED);
        let value: serde_json::Value = serde_json::from_slice(
            &axum::body::to_bytes(response.into_body(), 4096)
                .await
                .unwrap(),
        )
        .unwrap();
        let token = value["statusToken"].as_str().unwrap();
        assert!(
            access
                .deletion_job_status(token)
                .unwrap()
                .contains(&"issuance audit")
        );
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/account/deletion/status")
                    .header("authorization", format!("Bearer {token}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert!(
            delete_account(&state, person.id.clone(), BTreeMap::new())
                .await
                .is_err()
        );
        assert_eq!(access.pending_deletion_jobs().len(), 1);
        std::fs::remove_dir(&audit).unwrap();
        std::fs::rename(&backup, &audit).unwrap();
        delete_account(&state, person.id.clone(), BTreeMap::new())
            .await
            .unwrap();
        assert!(access.pending_deletion_jobs().is_empty());
        let records = std::fs::read_to_string(audit).unwrap();
        assert!(records.contains("account.deletion-status-issued"));
        assert!(records.contains(&crate::access::digest(token)));
        assert!(!records.contains(token));
    }

    #[tokio::test]
    async fn account_deletion_requires_cookie_csrf_and_rejects_a_person_id() {
        use axum::{
            body::Body,
            http::{Request, StatusCode},
        };
        use tower::ServiceExt;
        let root = tempfile::tempdir().unwrap();
        let access = Access::open_hosted(root.path()).unwrap();
        let link = access
            .issue_link("route@example.test", LinkPurpose::Signup)
            .unwrap()
            .unwrap();
        let person = access
            .complete_hosted_link(&link, "Person", "long enough password")
            .await
            .unwrap();
        let link = access
            .issue_link("foreign@example.test", LinkPurpose::Signup)
            .unwrap()
            .unwrap();
        let foreign = access
            .complete_hosted_link(&link, "Foreign", "long enough password")
            .await
            .unwrap();
        let org = access.organizations_for(&person.id)[0].id.clone();
        let (cookie, csrf) = access
            .sign_in("route@example.test", "long enough password")
            .unwrap();
        access
            .configure_mail(
                Arc::new(Outbox::open(&root.path().join("outbox")).unwrap()),
                20,
                true,
            )
            .unwrap();
        let state = AppState {
            storage: FsStorage::new(root.path()).unwrap().with_hosted(true),
            access: access.clone(),
            preview: None,
            public_origin: None,
            report_origin: None,
        };
        let app = super::super::build_app(state);
        for path in ["/api/account/deletion", "/api/account/data-deletion"] {
            let response = app
                .clone()
                .oneshot(
                    Request::builder()
                        .uri(path)
                        .header("cookie", format!("rv_session={cookie}"))
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            assert_eq!(response.headers()["cache-control"], "private, no-store");
        }
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/account/deletion?person=foreign")
                    .header("cookie", format!("rv_session={cookie}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        let request = |body: &'static str, csrf_header: Option<&str>| {
            let mut builder = Request::builder()
                .method("POST")
                .uri("/api/account/deletion")
                .header("content-type", "application/json")
                .header("cookie", format!("rv_session={cookie}"));
            if let Some(value) = csrf_header {
                builder = builder.header("x-richview-csrf", value);
            }
            builder.body(Body::from(body)).unwrap()
        };
        assert_eq!(
            app.clone()
                .oneshot(request("{}", None))
                .await
                .unwrap()
                .status(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            app.clone()
                .oneshot(request(r#"{"person":"another"}"#, Some(&csrf)))
                .await
                .unwrap()
                .status(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(access.pending_deletion_jobs().len(), 0);
        let plan = access.deletion_preflight(&person.id).unwrap();
        let body = format!(
            r#"{{"scope":"{}","confirm":true}}"#,
            plan["scope"].as_str().unwrap()
        );
        let post = |path: &str, body: String| {
            Request::builder()
                .method("POST")
                .uri(path)
                .header("content-type", "application/json")
                .header("cookie", format!("rv_session={cookie}"))
                .header("x-richview-csrf", &csrf)
                .body(Body::from(body))
                .unwrap()
        };
        assert_eq!(
            app.clone()
                .oneshot(post("/api/account/deletion", body.clone()))
                .await
                .unwrap()
                .status(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            app.clone()
                .oneshot(post(
                    "/api/account/deletion/verify",
                    r#"{"password":"incorrect"}"#.into()
                ))
                .await
                .unwrap()
                .status(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            app.clone()
                .oneshot(post(
                    "/api/account/deletion/verify",
                    r#"{"password":"long enough password"}"#.into()
                ))
                .await
                .unwrap()
                .status(),
            StatusCode::OK
        );
        assert_eq!(
            app.clone()
                .oneshot(post(
                    "/api/account/deletion/verify/github",
                    r#"{"person":"foreign"}"#.into()
                ))
                .await
                .unwrap()
                .status(),
            StatusCode::BAD_REQUEST
        );
        let successor_body = |target: &str| {
            json!({"scope":plan["scope"],"confirm":true,
            "successors":BTreeMap::from([(org.clone(), target.to_owned())])})
            .to_string()
        };
        let foreign_response = app
            .clone()
            .oneshot(post("/api/account/deletion", successor_body(&foreign.id)))
            .await
            .unwrap();
        let unknown_response = app
            .clone()
            .oneshot(post(
                "/api/account/deletion",
                successor_body("unknown-person"),
            ))
            .await
            .unwrap();
        assert_eq!(foreign_response.status(), StatusCode::CONFLICT);
        assert_eq!(unknown_response.status(), StatusCode::CONFLICT);
        assert_eq!(
            axum::body::to_bytes(foreign_response.into_body(), 4096)
                .await
                .unwrap(),
            axum::body::to_bytes(unknown_response.into_body(), 4096)
                .await
                .unwrap()
        );
        let forged =
            json!({"scope":plan["scope"],"confirm":true,"person":"other-person"}).to_string();
        assert_eq!(
            app.clone()
                .oneshot(post("/api/account/deletion", forged))
                .await
                .unwrap()
                .status(),
            StatusCode::BAD_REQUEST
        );
        let data_plan = access.data_deletion_preflight(&person.id).unwrap();
        let forged =
            json!({"scope":data_plan["scope"],"confirm":true,"person":"other-person"}).to_string();
        assert_eq!(
            app.clone()
                .oneshot(post("/api/account/data-deletion", forged))
                .await
                .unwrap()
                .status(),
            StatusCode::BAD_REQUEST
        );
        let data = json!({"scope":data_plan["scope"],"confirm":true}).to_string();
        assert_eq!(
            app.clone()
                .oneshot(post("/api/account/data-deletion", data))
                .await
                .unwrap()
                .status(),
            StatusCode::OK
        );
        let accepted = Request::builder()
            .method("POST")
            .uri("/api/account/deletion")
            .header("content-type", "application/json")
            .header("cookie", format!("rv_session={cookie}"))
            .header("x-richview-csrf", &csrf)
            .body(Body::from(body))
            .unwrap();
        let response = app.clone().oneshot(accepted).await.unwrap();
        assert_eq!(response.status(), StatusCode::ACCEPTED);
        let bytes = axum::body::to_bytes(response.into_body(), 4096)
            .await
            .unwrap();
        let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        let token = value["statusToken"].as_str().unwrap();
        let audit = std::fs::read_to_string(root.path().join(".access/audit.log")).unwrap();
        assert!(audit.contains("account.deletion-status-issued"));
        assert!(!audit.contains(token));
        let request = |method, uri, credential: &str| {
            Request::builder()
                .method(method)
                .uri(uri)
                .header("authorization", format!("Bearer {credential}"))
                .body(Body::empty())
                .unwrap()
        };
        assert_eq!(
            app.clone()
                .oneshot(request("GET", "/api/account/deletion/status", token))
                .await
                .unwrap()
                .status(),
            StatusCode::OK
        );
        assert_eq!(
            app.clone()
                .oneshot(request("GET", "/api/account/deletion", token))
                .await
                .unwrap()
                .status(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            app.clone()
                .oneshot(request("POST", "/api/account/deletion", token))
                .await
                .unwrap()
                .status(),
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            app.oneshot(request(
                "GET",
                "/api/account/deletion/status",
                "rvd_invalid"
            ))
            .await
            .unwrap()
            .status(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(access.pending_deletion_jobs().len(), 1);
    }
}

/// Audit every operator attempt before acting; a failed completion audit is an uncertain outcome.
pub async fn operator_action(state: &AppState, action: OperatorAction) -> Result<Value, String> {
    if !state.access.is_hosted() || !state.storage.is_hosted() {
        return Err("Operator actions require hosted mode".into());
    }
    let (kind, target) = match &action {
        OperatorAction::ListOrgs => ("list-orgs", String::new()),
        OperatorAction::SetSuspended { org, .. } => ("suspension", org.clone()),
        OperatorAction::DeleteReport { org, slug } => ("delete-report", format!("{org}/{slug}")),
        OperatorAction::DisablePerson { person, .. } => ("disable-person", person.clone()),
        OperatorAction::SetSignupsPaused { .. } => ("signups", String::new()),
        OperatorAction::PendingLinks => ("pending-links", String::new()),
        OperatorAction::DispatchManual { id } => ("dispatch-manual", id.clone()),
        OperatorAction::Summary => ("summary", String::new()),
    };
    state
        .access
        .audit_operator(&format!("operator.attempt.{kind}"), &target, true)
        .map_err(|_| "Operator audit unavailable; no action taken".to_owned())?;
    let result = run_action(state, action).await;
    match result {
        Ok(value) => {
            state.access.audit_operator(&format!("operator.complete.{kind}"), &target, true)
                .map_err(|_| "Operator action may have completed, but its completion audit failed; inspect state before retrying".to_owned())?;
            Ok(value)
        }
        Err(message) => {
            let _ =
                state
                    .access
                    .audit_operator(&format!("operator.refused.{kind}"), &target, false);
            Err(message)
        }
    }
}

async fn run_action(state: &AppState, action: OperatorAction) -> Result<Value, String> {
    match action {
        OperatorAction::ListOrgs => {
            let mut rows = Vec::new();
            for org in state.access.operator_organizations() {
                let (bytes, reports) = state.storage.operator_usage(&org.id)?;
                rows.push(json!({"id":org.id,"name":org.name,"suspended":org.suspended,"bytes":bytes,"reports":reports}));
            }
            Ok(json!({"organizations":rows}))
        }
        OperatorAction::SetSuspended { org, suspended } => {
            ReportKey::hosted(&org, "operator")?;
            let _publication = state.access.publication.clone().lock_owned().await;
            state
                .access
                .operator_set_suspended(&org, suspended)
                .map_err(|_| "Organization not found")?;
            Ok(json!({"org":org,"suspended":suspended}))
        }
        OperatorAction::DeleteReport { org, slug } => {
            let key = ReportKey::hosted(&org, &slug)?;
            let publication = state.access.publication.clone().lock_owned().await;
            if !state
                .access
                .operator_organizations()
                .iter()
                .any(|o| o.id == org)
            {
                return Err("Organization not found".into());
            }
            let store = state.storage.clone();
            let key_text = key.as_str().to_owned();
            let deleted = tokio::task::spawn_blocking(move || {
                let _publication = publication;
                store.delete_report(&key_text)
            })
            .await
            .map_err(|_| "Report deletion may have partially completed; inspect before retrying")?
            .map_err(|_| "Report deletion may have partially completed; inspect before retrying")?;
            if !deleted {
                return Err("Report not found".into());
            }
            Ok(json!({"org":org,"slug":slug,"deleted":true}))
        }
        OperatorAction::DisablePerson { person, disabled } => {
            if person.is_empty()
                || person.len() > 128
                || !person
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            {
                return Err("Invalid person id".into());
            }
            let _publication = state.access.publication.clone().lock_owned().await;
            state
                .access
                .operator_disable_person(&person, disabled)
                .map_err(|_| "Person not found")?;
            Ok(json!({"person":person,"disabled":disabled}))
        }
        OperatorAction::SetSignupsPaused { paused } => {
            state
                .access
                .operator_set_signups_paused(paused)
                .map_err(|_| "Could not change signup state")?;
            Ok(json!({"signupsPaused":paused}))
        }
        OperatorAction::PendingLinks => {
            let links = state.access.operator_pending_links()?;
            let requests = if state.access.manual_outbox() == Some(true) {
                state
                    .access
                    .mail_queue()
                    .ok_or("Mail unavailable")?
                    .pending_manual()?
                    .into_iter()
                    // A request whose invitation was cancelled or replaced, as sharing a report
                    // again with the same address does, cannot be dispatched: the operator
                    // sees one mail to send for that address, not two.
                    .filter(|request| {
                        request.invitation.as_deref().is_none_or(|id| {
                            state.access.invitation_view(id).is_some_and(|view| {
                                view.invitation.email == request.to
                                    && state
                                        .access
                                        .invitation_can_be_mailed(id, &view.invitation.inviter)
                            })
                        })
                    })
                    .collect()
            } else {
                Vec::new()
            };
            Ok(json!({"links":links,"manualRequests":requests}))
        }
        OperatorAction::DispatchManual { id } => {
            use crate::{access::LinkPurpose, mail::ManualKind};
            if state.access.manual_outbox() != Some(true) {
                return Err("Manual outbox is not configured".into());
            }
            let _privacy = state.access.mail_privacy.clone().lock_owned().await;
            let queue = state.access.mail_queue().ok_or("Mail unavailable")?;
            let origin = state
                .public_origin
                .as_deref()
                .ok_or("Public origin missing")?;
            let base = reqwest::Url::parse(origin).map_err(|_| "Invalid public origin")?;
            let mut issue = |request: &crate::mail::ManualRequest| {
                let purpose = match request.kind {
                    ManualKind::Signup => LinkPurpose::Signup,
                    ManualKind::Reset | ManualKind::AlreadyRegistered => LinkPurpose::Reset,
                    ManualKind::Invite => {
                        // The invitation may have been cancelled or accepted since it was queued.
                        let view = request
                            .invitation
                            .as_deref()
                            .and_then(|id| state.access.invitation_view(id))
                            .filter(|view| {
                                view.invitation.email == request.to
                                    && state.access.invitation_can_be_mailed(
                                        &view.invitation.id,
                                        &view.invitation.inviter,
                                    )
                            })
                            .ok_or("Invitation is no longer open")?;
                        let token = state
                            .access
                            .issue_invitation_link(&view.invitation)?
                            .ok_or("Link request is throttled")?;
                        let link = base
                            .join(&format!("/link/{token}"))
                            .map_err(|_| "Invalid link")?;
                        return Ok(invitation_mail(state, &view, link.as_str()));
                    }
                    ManualKind::VerifyDeletion => {
                        let session = request
                            .deletion_session
                            .as_deref()
                            .ok_or("Verification session missing")?;
                        let token = state
                            .access
                            .issue_deletion_verification_link(&request.to, session)?
                            .ok_or("Link request is throttled")?;
                        let link = base
                            .join(&format!("/link/{token}"))
                            .map_err(|_| "Invalid link")?;
                        return Ok(crate::mail::Mail {
                            to: request.to.clone(),
                            subject: "Confirm your RichView deletion request".into(),
                            body: format!(
                                "Confirm your identity in the browser where you started:\n{link}\nThis link expires in one hour."
                            ),
                            html: None,
                        });
                    }
                };
                let token = if matches!(
                    request.kind,
                    crate::mail::ManualKind::Signup | crate::mail::ManualKind::AlreadyRegistered
                ) {
                    state.access.issue_anonymous_link(&request.to, purpose)?
                } else {
                    state.access.issue_link(&request.to, purpose)?
                }
                .ok_or("Link request is throttled")?;
                let link = base
                    .join(&format!("/link/{token}"))
                    .map_err(|_| "Invalid link")?;
                let (subject, body) = match request.kind {
                    ManualKind::Signup => (
                        "Finish creating your RichView account",
                        super::mail_texts::signup(link.as_str()),
                    ),
                    ManualKind::Reset => (
                        "Reset your RichView password",
                        super::mail_texts::reset(link.as_str()),
                    ),
                    ManualKind::AlreadyRegistered => (
                        "Your RichView account",
                        super::mail_texts::already_registered(link.as_str()),
                    ),
                    ManualKind::Invite | ManualKind::VerifyDeletion => {
                        return Err("Request is no longer open".into());
                    }
                };
                Ok(crate::mail::Mail {
                    to: request.to.clone(),
                    subject: subject.into(),
                    body,
                    html: None,
                })
            };
            let mail = queue.dispatch_manual(&id, &mut issue)?;
            Ok(json!({"to":mail.to,"subject":mail.subject,"body":mail.body}))
        }
        OperatorAction::Summary => {
            let (waiting, oldest, sent, total, remaining) = match state.access.mail_queue() {
                Some(queue) => {
                    let (waiting, oldest, total) = queue.summary()?;
                    (
                        waiting,
                        oldest,
                        queue.sent_since_start(),
                        total,
                        Some(queue.remaining_allowances()),
                    )
                }
                None => (0, None, 0, 0, None),
            };
            let bytes = state.storage.operator_total_bytes()?;
            let (paused, room) = state.access.signup_account_status();
            let mut reasons = Vec::new();
            if paused {
                reasons.push("manual-pause");
            }
            if !room {
                reasons.push("account-limit");
            }
            if !state.storage.signup_space_available_at(bytes) {
                reasons.push("storage-limit");
            }
            match remaining {
                None => reasons.push("mail-unavailable"),
                Some((_, 0)) => reasons.push("signup-mail-limit"),
                Some(_) => {}
            }
            Ok(json!({
                "accounts": state.access.users().len(), "organizations": state.access.operator_organizations().len(),
                "bytes": bytes, "accountsHalfFull": state.access.operator_accounts_half_full(),
                "storageHalfFull": state.storage.operator_storage_half_full(bytes),
                "signupsPaused": paused, "signupsOpen": reasons.is_empty(), "signupClosedReasons": reasons,
                "mailsRemainingToday": remaining.map_or(0, |(daily, _)| daily),
                "mailsSent": null, "refusals": null, "mailsWaiting": waiting,
                "oldestMailAgeSeconds": oldest, "mailsSentSinceStart": sent, "mailsSentTotal": total,
            }))
        }
    }
}

#[cfg(test)]
mod usage_tests {
    use super::*;
    use crate::{
        access::{Access, LinkPurpose},
        storage::FsStorage,
    };

    #[tokio::test]
    async fn usage_refuses_excess_scans_before_reading_storage() {
        let dir = tempfile::tempdir().unwrap();
        let access = Access::open_hosted(dir.path()).unwrap();
        let token = access
            .issue_link("usage@example.test", LinkPurpose::Signup)
            .unwrap()
            .unwrap();
        let user = access
            .complete_hosted_link(&token, "Usage", "a-long-password")
            .await
            .unwrap();
        let org = access.organizations_for(&user.id)[0].id.clone();
        let (_, token) = access
            .create_self_token_for_fixture(&user.id, &org, "test")
            .unwrap();
        let principal = access.authenticate(Some(&token), None);
        let state = AppState {
            storage: FsStorage::new(dir.path()).unwrap().with_hosted(true),
            access,
            preview: None,
            public_origin: None,
            report_origin: None,
        };
        let first = usage_workers().clone().try_acquire_owned().unwrap();
        let second = usage_workers().clone().try_acquire_owned().unwrap();
        assert!(account_usage(&state, &principal, &org).await.is_err());
        drop((first, second));
        let usage = account_usage(&state, &principal, &org).await.unwrap();
        assert_eq!((usage.bytes, usage.reports), (0, 0));
    }
}
