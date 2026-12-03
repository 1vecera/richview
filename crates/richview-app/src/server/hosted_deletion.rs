//! The forms of the Account page's two deletions. They carry no deletion logic of their own: each
//! form post goes through the same `auth::mutating` guard as the JSON routes (the CSRF token and
//! the origin), and then calls the JSON route's own handler, so the verification window, the
//! scope check, the mail flush, the audit and the job are the ones `deletion.rs` keeps. These
//! handlers only turn what the person types into that request and what comes back into a page.
//!
//! The status key of a closed account is shown once, on the page that answers the confirmation. It
//! is never put in an address, a redirect or a log: the page that checks it takes it in a form body.
use super::{
    hosted_deletion_pages::{self as pages, Kind, Preflight, Step},
    hosted_page, hosted_session, hosted_social,
};
use crate::{
    access::AccessError,
    server::{
        AppState, auth,
        deletion::{self, AccountRequest, DataRequest, EmptyQuery, PasswordProof},
    },
};
use axum::{
    Form, Json,
    extract::{Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde_json::Value;
use std::collections::BTreeMap;

/// Largest answer of a JSON handler this module reads back.
const ANSWER_BYTES: usize = 64 * 1024;

/// A page for a signed-in person, never cached: it names their reports and may hold a key.
fn answer(status: StatusCode, title: &str, body: &str) -> Response {
    let mut response = hosted_page(title, body);
    *response.status_mut() = status;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

/// What a JSON handler answered: status, headers and the JSON body (`null` when it has none).
async fn read(response: Response) -> (StatusCode, HeaderMap, Value) {
    let (parts, body) = response.into_parts();
    let bytes = axum::body::to_bytes(body, ANSWER_BYTES)
        .await
        .unwrap_or_default();
    (
        parts.status,
        parts.headers,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// The words of an error a JSON handler gave.
fn error_words(body: &Value) -> String {
    body["error"]
        .as_str()
        .unwrap_or("Something went wrong")
        .to_owned()
}

/// Whether what was typed is the confirmation phrase, without case or extra spaces.
fn typed(text: &str, phrase: &str) -> bool {
    let said: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
    said.join(" ") == phrase
}

/// One field of a form read as pairs.
fn field<'a>(fields: &'a [(String, String)], name: &str) -> &'a str {
    fields
        .iter()
        .find(|(key, _)| key == name)
        .map_or("", |(_, value)| value.as_str())
}

/// The title each report goes by, from its latest version. A report whose title cannot be read is
/// left out, and the page lists it by its address alone.
fn report_titles<'a>(
    state: &AppState,
    keys: impl Iterator<Item = &'a String>,
) -> BTreeMap<String, String> {
    keys.filter_map(|key| {
        let summary = state.storage.summary(key, None).ok().flatten()?;
        let title = summary["frontmatter"]["title"].as_str()?.trim();
        (!title.is_empty()).then(|| (key.clone(), title.chars().take(120).collect()))
    })
    .collect()
}

/// The page of one action: the server's preflight in words, then the steps. `problem` says first
/// what went wrong with what the person just did.
async fn render(
    state: &AppState,
    headers: &HeaderMap,
    kind: Kind,
    status: StatusCode,
    problem: Option<&str>,
    password_problem: Option<&str>,
) -> Response {
    let caller = auth::caller(state, headers);
    let hosted = match hosted_session(state, &caller) {
        Ok(hosted) => hosted,
        Err(response) => return response,
    };
    if !state.access.is_hosted() {
        return auth::not_found();
    }
    let person = &hosted.person.id;
    let value = match kind {
        Kind::Data => state.access.data_deletion_preflight(person),
        Kind::Account => state.access.deletion_preflight(person),
    };
    let mut preflight: Preflight = match value {
        Ok(value) => serde_json::from_value(value).unwrap_or_default(),
        Err(AccessError::NotFound) => return auth::not_found(),
        Err(_) => {
            return answer(
                StatusCode::SERVICE_UNAVAILABLE,
                kind.title(),
                &pages::outcome(
                    &hosted.nav(),
                    kind,
                    "This page is unavailable",
                    "<p class=\"del-lede\">Nothing was changed. Try again in a moment.</p>",
                    &[(kind.path(), "Try again"), ("/account", "Back to Account")],
                ),
            );
        }
    };
    // A deleted report leaves its address and access record behind, and the server's plan still
    // names it; the page lists only the reports that still hold something.
    let alive = |key: &String| {
        state
            .storage
            .list_versions(key)
            .map_or(true, |v| !v.is_empty())
    };
    preflight.plan.reports.retain(alive);
    for org in &mut preflight.plan.organizations {
        org.reports.retain(alive);
    }
    preflight.titles = report_titles(
        state,
        preflight
            .plan
            .reports
            .iter()
            .chain(
                preflight
                    .plan
                    .organizations
                    .iter()
                    .flat_map(|org| &org.reports),
            )
            .chain(preflight.pending.iter().flatten()),
    );
    let providers = hosted_social::verification_providers(state, person);
    let step = Step {
        kind,
        preflight: &preflight,
        csrf: &hosted.csrf,
        verified_left: caller
            .session
            .as_deref()
            .and_then(|session| state.access.deletion_verified_for(session)),
        has_password: state.access.has_password(person),
        providers: &providers,
        problem,
        password_problem,
    };
    answer(status, kind.title(), &pages::page(&hosted.nav(), &step))
}

/// `GET /account/delete-data`.
pub async fn delete_data_page(State(state): State<AppState>, headers: HeaderMap) -> Response {
    render(&state, &headers, Kind::Data, StatusCode::OK, None, None).await
}

/// `GET /account/delete-account`.
pub async fn delete_account_page(State(state): State<AppState>, headers: HeaderMap) -> Response {
    render(&state, &headers, Kind::Account, StatusCode::OK, None, None).await
}

/// Back to the action's page, once the person's verification counts.
fn back_to(kind: Kind) -> Response {
    let mut response = (
        StatusCode::SEE_OTHER,
        [(header::LOCATION, HeaderValue::from_static(kind.path()))],
    )
        .into_response();
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

#[derive(serde::Deserialize)]
pub struct VerifyForm {
    csrf: String,
    password: String,
    action: String,
}

/// `POST /ui/account/deletion/verify`: the password form of the verification step.
pub async fn verify_password_form(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<VerifyForm>,
) -> Response {
    let Some(kind) = Kind::parse(&form.action) else {
        return super::api_error(StatusCode::BAD_REQUEST, "Unknown action");
    };
    let guarded = auth::with_csrf(&headers, &form.csrf);
    if let Err(response) = auth::mutating(&state, &guarded) {
        return response;
    }
    let (status, _, body) = read(
        deletion::verify_password(
            State(state.clone()),
            guarded,
            Ok(Json(PasswordProof {
                password: form.password,
            })),
        )
        .await,
    )
    .await;
    match status {
        StatusCode::OK => back_to(kind),
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
            render(
                &state,
                &headers,
                kind,
                StatusCode::UNAUTHORIZED,
                None,
                Some("That password is not right. Try again."),
            )
            .await
        }
        StatusCode::TOO_MANY_REQUESTS => {
            render(
                &state,
                &headers,
                kind,
                StatusCode::TOO_MANY_REQUESTS,
                None,
                Some("Too many attempts. Wait a little, then try again."),
            )
            .await
        }
        _ => {
            render(
                &state,
                &headers,
                kind,
                status,
                None,
                Some(&error_words(&body)),
            )
            .await
        }
    }
}

/// The server's own preflight words, to keep what a page will not be able to ask for later.
fn keeps_of(state: &AppState, kind: Kind, person: &str) -> Vec<String> {
    let value = match kind {
        Kind::Data => state.access.data_deletion_preflight(person),
        Kind::Account => state.access.deletion_preflight(person),
    };
    value
        .ok()
        .and_then(|value| serde_json::from_value::<Preflight>(value).ok())
        .map(|preflight| preflight.plan.keeps)
        .unwrap_or_default()
}

/// `POST /ui/account/data-deletion`: the confirmation of "Delete my data".
pub async fn confirm_data_deletion(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(fields): Form<Vec<(String, String)>>,
) -> Response {
    let kind = Kind::Data;
    let guarded = auth::with_csrf(&headers, field(&fields, "csrf"));
    let caller = match auth::mutating(&state, &guarded) {
        Ok(caller) => caller,
        Err(response) => return response,
    };
    let hosted = match hosted_session(&state, &caller) {
        Ok(hosted) => hosted,
        Err(response) => return response,
    };
    if !typed(field(&fields, "confirmation"), kind.phrase()) {
        return render(
            &state,
            &headers,
            kind,
            StatusCode::BAD_REQUEST,
            Some("Type the words exactly as shown to confirm. Nothing was deleted."),
            None,
        )
        .await;
    }
    let keeps = keeps_of(&state, kind, &hosted.person.id);
    let request = DataRequest {
        scope: field(&fields, "scope").to_owned(),
        confirm: true,
    };
    let (status, _, body) =
        read(deletion::delete_data(State(state.clone()), guarded, Ok(Json(request))).await).await;
    let nav = hosted.nav();
    match status {
        StatusCode::OK => answer(
            StatusCode::OK,
            "Your data is deleted",
            &pages::data_done(&nav, body["reports"].as_u64().unwrap_or(0), &keeps),
        ),
        StatusCode::ACCEPTED => answer(
            StatusCode::ACCEPTED,
            "Deleting is under way",
            &pages::data_pending(&nav),
        ),
        StatusCode::UNAUTHORIZED => {
            render(
                &state,
                &headers,
                kind,
                StatusCode::UNAUTHORIZED,
                Some("Your confirmation ran out, so nothing was deleted. Confirm it is you again."),
                None,
            )
            .await
        }
        StatusCode::CONFLICT => {
            render(
                &state,
                &headers,
                kind,
                StatusCode::CONFLICT,
                Some(&format!(
                    "{}. What this deletes is shown again below.",
                    error_words(&body).trim_end_matches('.')
                )),
                None,
            )
            .await
        }
        StatusCode::SERVICE_UNAVAILABLE => {
            render(
                &state,
                &headers,
                kind,
                StatusCode::SERVICE_UNAVAILABLE,
                Some(&error_words(&body)),
                None,
            )
            .await
        }
        // The server could not say how far it got: some reports may be gone already.
        _ => answer(
            status,
            "Deleting may have started",
            &pages::data_unknown(&nav),
        ),
    }
}

/// `POST /ui/account/deletion`: the confirmation of "Delete my account".
pub async fn confirm_account_deletion(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(fields): Form<Vec<(String, String)>>,
) -> Response {
    let kind = Kind::Account;
    let guarded = auth::with_csrf(&headers, field(&fields, "csrf"));
    let caller = match auth::mutating(&state, &guarded) {
        Ok(caller) => caller,
        Err(response) => return response,
    };
    let hosted = match hosted_session(&state, &caller) {
        Ok(hosted) => hosted,
        Err(response) => return response,
    };
    if !typed(field(&fields, "confirmation"), kind.phrase()) {
        return render(
            &state,
            &headers,
            kind,
            StatusCode::BAD_REQUEST,
            Some("Type the words exactly as shown to confirm. Nothing was deleted."),
            None,
        )
        .await;
    }
    // What stays is read before the account goes: afterwards the preflight is no longer there.
    let keeps = keeps_of(&state, kind, &hosted.person.id);
    let successors: BTreeMap<String, String> = fields
        .iter()
        .filter(|(_, person)| !person.is_empty())
        .filter_map(|(name, person)| {
            name.strip_prefix("successor_")
                .map(|org| (org.to_owned(), person.clone()))
        })
        .collect();
    let request = AccountRequest {
        scope: field(&fields, "scope").to_owned(),
        confirm: true,
        successors,
    };
    let (status, out, body) =
        read(deletion::delete_account(State(state.clone()), guarded, Ok(Json(request))).await)
            .await;
    match status {
        StatusCode::ACCEPTED => {
            let Some(token) = body["statusToken"].as_str() else {
                return answer(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Your account may be closed",
                    &pages::outcome(
                        &hosted.nav(),
                        kind,
                        "Your account may be closed",
                        "<p class=\"del-lede\">The server did not give a status key, so this page cannot show how the removal is going. Your account may already be closed.</p>",
                        &[("/account", "Back to Account")],
                    ),
                );
            };
            let mut response = answer(
                StatusCode::OK,
                "Your account is closed",
                &pages::account_done(token, &keeps),
            );
            // The same answer that closed the session and asks the browser to clear its stored
            // drafts is the one the person sees.
            for value in out.get_all(header::SET_COOKIE) {
                response.headers_mut().append(header::SET_COOKIE, value.clone());
            }
            if let Some(value) = out.get("clear-site-data") {
                response.headers_mut().insert("clear-site-data", value.clone());
            }
            response
        }
        StatusCode::UNAUTHORIZED => {
            render(
                &state,
                &headers,
                kind,
                StatusCode::UNAUTHORIZED,
                Some("Your confirmation ran out, so nothing was deleted. Confirm it is you again."),
                None,
            )
            .await
        }
        StatusCode::CONFLICT => {
            render(
                &state,
                &headers,
                kind,
                StatusCode::CONFLICT,
                Some("The account was not closed. Something changed since you opened this page, or a new owner is missing. What this deletes is shown again below."),
                None,
            )
            .await
        }
        StatusCode::SERVICE_UNAVAILABLE => {
            render(
                &state,
                &headers,
                kind,
                StatusCode::SERVICE_UNAVAILABLE,
                Some(&error_words(&body)),
                None,
            )
            .await
        }
        // The server could not say whether it started: no sign-in, no promise that nothing happened.
        _ => answer(
            status,
            "Closing your account may have started",
            &pages::account_unknown(&hosted.nav(), &error_words(&body)),
        ),
    }
}

/// `GET /account/deletion-status`: the page that takes a status key. Anyone may open it.
pub async fn status_page() -> Response {
    answer(StatusCode::OK, "Check a deletion", &pages::status_form())
}

#[derive(serde::Deserialize)]
pub struct StatusForm {
    token: String,
}

/// `POST /account/deletion-status`: what a status key says. The key arrives in the form body and
/// is checked by the status route's own handler as the bearer it is.
pub async fn check_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<StatusForm>,
) -> Response {
    if !auth::same_origin(&headers) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let mut asking = HeaderMap::new();
    let bearer = HeaderValue::from_str(&format!("Bearer {}", form.token.trim()));
    let Ok(bearer) = bearer else {
        return answer(
            StatusCode::OK,
            "Check a deletion",
            &pages::status_result(None, ""),
        );
    };
    asking.insert(header::AUTHORIZATION, bearer);
    let (status, _, body) =
        read(deletion::job_status(State(state), asking, Ok(Query(EmptyQuery {}))).await).await;
    match status {
        StatusCode::OK => {
            let stores: Vec<String> = body["pending"]
                .as_array()
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|item| item.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default();
            let words: Vec<&str> = stores.iter().map(String::as_str).collect();
            answer(
                StatusCode::OK,
                "Still being removed",
                &pages::status_result(Some(words.as_slice()), &form.token),
            )
        }
        // A key the server does not know, a malformed one and an expired one look the same.
        StatusCode::NOT_FOUND | StatusCode::UNAUTHORIZED => answer(
            StatusCode::OK,
            "Check a deletion",
            &pages::status_result(None, ""),
        ),
        _ => answer(
            StatusCode::SERVICE_UNAVAILABLE,
            "Status is unavailable",
            &pages::status_unavailable(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        access::{Access, LinkPurpose},
        mail::Outbox,
        storage::FsStorage,
    };
    use axum::{
        Router,
        body::Body,
        http::{Request, StatusCode},
    };
    use std::sync::Arc;
    use tower::ServiceExt;

    const PASSWORD: &str = "long enough password";

    struct Fixture {
        root: tempfile::TempDir,
        access: Access,
        app: Router,
        cookie: String,
        csrf: String,
        org: String,
        person: String,
    }

    /// A hosted server with Alice, who is alone in her organization and owns one report, and, when
    /// `shared` is set, Bob, who joined her organization as an admin.
    async fn fixture(shared: bool) -> Fixture {
        let root = tempfile::tempdir().unwrap();
        let access = Access::open_hosted(root.path()).unwrap();
        let mut people = Vec::new();
        for (email, name) in [("alice@example.test", "Alice"), ("bob@example.test", "Bob")] {
            let link = access
                .issue_link(email, LinkPurpose::Signup)
                .unwrap()
                .unwrap();
            people.push(
                access
                    .complete_hosted_link(&link, name, PASSWORD)
                    .await
                    .unwrap(),
            );
        }
        let (alice, bob) = (people[0].id.clone(), people[1].id.clone());
        let org = access.organizations_for(&alice)[0].id.clone();
        drop(access);
        // The report and the membership are written into the stored state; the server reads it back.
        let state_path = root.path().join(".access/state.json");
        let mut state: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&state_path).unwrap()).unwrap();
        state["acls"][format!("{org}/quarter")] = serde_json::json!(
            {"org": org, "owner": alice, "visibility": "private", "grants": []}
        );
        if shared {
            state["memberships"]
                .as_array_mut()
                .unwrap()
                .push(serde_json::json!(
                    {"person": bob, "org": org, "role": "admin", "created": "now"}
                ));
        }
        std::fs::write(&state_path, serde_json::to_vec(&state).unwrap()).unwrap();
        let version = root.path().join("orgs").join(&org).join("quarter/1.0.0");
        std::fs::create_dir_all(&version).unwrap();
        std::fs::write(version.join("source.rmd"), b"synthetic").unwrap();
        std::fs::write(
            version.join("meta.json"),
            br#"{"frontmatter":{"title":"Quarterly results"},"createdAt":"2026-11-01T00:00:00Z"}"#,
        )
        .unwrap();
        let access = Access::open_hosted(root.path()).unwrap();
        access
            .configure_mail(
                Arc::new(Outbox::open(&root.path().join("outbox")).unwrap()),
                20,
                true,
            )
            .unwrap();
        let (cookie, csrf) = access.sign_in("alice@example.test", PASSWORD).unwrap();
        let app = crate::server::build_app(AppState {
            storage: FsStorage::new(root.path()).unwrap().with_hosted(true),
            access: access.clone(),
            preview: None,
            public_origin: None,
            report_origin: None,
        });
        Fixture {
            root,
            access,
            app,
            cookie,
            csrf,
            org,
            person: alice,
        }
    }

    impl Fixture {
        fn report_exists(&self) -> bool {
            self.root
                .path()
                .join("orgs")
                .join(&self.org)
                .join("quarter/1.0.0/source.rmd")
                .exists()
        }

        async fn get(&self, path: &str) -> (StatusCode, HeaderMap, String) {
            let request = Request::builder()
                .uri(path)
                .header("cookie", format!("rv_session={}", self.cookie))
                .body(Body::empty())
                .unwrap();
            self.send(request).await
        }

        /// A form post as the browser sends it: the session cookie, and the CSRF token in the body.
        async fn post(
            &self,
            path: &str,
            fields: &[(&str, &str)],
        ) -> (StatusCode, HeaderMap, String) {
            self.post_as(path, fields, &self.csrf, &[]).await
        }

        async fn post_as(
            &self,
            path: &str,
            fields: &[(&str, &str)],
            csrf: &str,
            extra: &[(&str, &str)],
        ) -> (StatusCode, HeaderMap, String) {
            let mut pairs = vec![("csrf", csrf)];
            pairs.extend_from_slice(fields);
            let mut request = Request::builder()
                .method("POST")
                .uri(path)
                .header("content-type", "application/x-www-form-urlencoded")
                .header("cookie", format!("rv_session={}", self.cookie));
            for (name, value) in extra {
                request = request.header(*name, *value);
            }
            self.send(request.body(Body::from(encode(&pairs))).unwrap())
                .await
        }

        async fn send(&self, request: Request<Body>) -> (StatusCode, HeaderMap, String) {
            let response = self.app.clone().oneshot(request).await.unwrap();
            let (status, headers) = (response.status(), response.headers().clone());
            let body = axum::body::to_bytes(response.into_body(), 1 << 20)
                .await
                .unwrap();
            (status, headers, String::from_utf8_lossy(&body).into_owned())
        }

        /// The password step, as the person does it.
        async fn verify(&self, action: &str) {
            let (status, headers, _) = self
                .post(
                    "/ui/account/deletion/verify",
                    &[("password", PASSWORD), ("action", action)],
                )
                .await;
            assert_eq!(status, StatusCode::SEE_OTHER);
            assert!(
                headers["location"]
                    .to_str()
                    .unwrap()
                    .starts_with("/account/delete-")
            );
        }
    }

    /// A form body: percent-encoded `name=value` pairs.
    fn encode(pairs: &[(&str, &str)]) -> String {
        let escape = |text: &str| -> String {
            text.bytes()
                .map(|byte| {
                    if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
                        char::from(byte).to_string()
                    } else {
                        format!("%{byte:02X}")
                    }
                })
                .collect()
        };
        pairs
            .iter()
            .map(|(name, value)| format!("{}={}", escape(name), escape(value)))
            .collect::<Vec<_>>()
            .join("&")
    }

    /// The `scope` the confirmation form of a page carries.
    fn scope_of(html: &str) -> String {
        let marker = "name=\"scope\" value=\"";
        let start = html.find(marker).expect("the page has a confirmation form") + marker.len();
        html[start..start + html[start..].find('"').unwrap()].to_owned()
    }

    #[tokio::test]
    async fn the_account_page_leads_to_both_deletions() {
        let f = fixture(false).await;
        let (status, headers, html) = f.get("/account").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers["cache-control"], "no-store");
        assert!(html.contains("href=\"/account/delete-data\""));
        assert!(html.contains("href=\"/account/delete-account\""));
        assert!(!html.contains("You confirmed it is you"));
        f.verify("data").await;
        let (_, _, html) = f.get("/account").await;
        assert!(html.contains("You confirmed it is you"));
    }

    #[tokio::test]
    async fn the_data_page_shows_the_plan_and_asks_for_the_password_before_it_offers_the_deletion()
    {
        let f = fixture(false).await;
        let (status, headers, html) = f.get("/account/delete-data").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers["cache-control"], "no-store");
        assert!(html.contains("Shared organization reports"));
        // The report goes by its title, with its address under it.
        assert!(html.contains(&format!(
            "<span class=\"del-title\">Quarterly results</span><code class=\"del-address\">{}/quarter</code>",
            f.org
        )));
        assert!(html.contains("mailto:daniel@richview.ai"));
        assert!(html.contains("action=\"/ui/account/deletion/verify\""));
        assert!(!html.contains("name=\"confirmation\""));
        // A wrong password is told in words and gives no access to the confirmation.
        let (status, _, html) = f
            .post(
                "/ui/account/deletion/verify",
                &[("password", "not the password"), ("action", "data")],
            )
            .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert!(html.contains("That password is not right"));
        assert!(!html.contains("name=\"confirmation\""));
        f.verify("data").await;
        let (_, _, html) = f.get("/account/delete-data").await;
        assert!(html.contains("name=\"confirmation\""));
        assert!(html.contains("action=\"/ui/account/data-deletion\""));
    }

    #[tokio::test]
    async fn deleting_data_through_the_form_removes_the_reports_and_keeps_the_account() {
        let f = fixture(false).await;
        f.verify("data").await;
        let (_, _, page) = f.get("/account/delete-data").await;
        let scope = scope_of(&page);
        // The words must be typed; anything else deletes nothing.
        let (status, _, html) = f
            .post(
                "/ui/account/data-deletion",
                &[("scope", &scope), ("confirmation", "yes")],
            )
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert!(html.contains("Nothing was deleted"));
        assert!(f.report_exists());
        let (status, headers, html) = f
            .post(
                "/ui/account/data-deletion",
                &[("scope", &scope), ("confirmation", "  Delete   MY data ")],
            )
            .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers["cache-control"], "no-store");
        assert!(html.contains("Your data is deleted"));
        assert!(html.contains("1 report was deleted"));
        assert!(!f.report_exists());
        // The account is still open.
        assert!(f.access.sign_in("alice@example.test", PASSWORD).is_ok());
        let (_, _, html) = f.get("/account/delete-data").await;
        assert!(html.contains("nothing here to delete"));
    }

    #[tokio::test]
    async fn the_confirmation_is_refused_without_a_recent_verification() {
        let f = fixture(false).await;
        // The page shows the form only after verification, but a post can be made at any time.
        let (_, _, page) = f.get("/account/delete-data").await;
        let scope = f.access.data_deletion_preflight(&f.person).unwrap()["scope"]
            .as_str()
            .unwrap()
            .to_owned();
        assert!(!page.contains(&scope));
        let (status, _, html) = f
            .post(
                "/ui/account/data-deletion",
                &[("scope", &scope), ("confirmation", "delete my data")],
            )
            .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert!(html.contains("Confirm it is you again"));
        assert!(html.contains("type=\"password\""));
        assert!(f.report_exists());
    }

    #[tokio::test]
    async fn every_form_needs_the_csrf_token_and_the_same_origin() {
        let f = fixture(false).await;
        f.verify("data").await;
        let scope = f.access.data_deletion_preflight(&f.person).unwrap()["scope"]
            .as_str()
            .unwrap()
            .to_owned();
        let confirm = [
            ("scope", scope.as_str()),
            ("confirmation", "delete my data"),
        ];
        let (status, _, _) = f
            .post_as("/ui/account/data-deletion", &confirm, "wrong", &[])
            .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        let (status, _, _) = f
            .post_as(
                "/ui/account/data-deletion",
                &confirm,
                &f.csrf,
                &[("sec-fetch-site", "cross-site")],
            )
            .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        let (status, _, _) = f
            .post_as(
                "/ui/account/data-deletion",
                &confirm,
                &f.csrf,
                &[("origin", "https://elsewhere.test"), ("host", "app.test")],
            )
            .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        for path in [
            "/ui/account/deletion",
            "/ui/account/deletion/verify",
            "/ui/account/deletion/verify/github",
        ] {
            let (status, _, _) = f
                .post_as(
                    path,
                    &[("password", PASSWORD), ("action", "data")],
                    "wrong",
                    &[],
                )
                .await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{path}");
        }
        assert!(f.report_exists());
        // Nobody signed in is sent to sign in.
        let response = f
            .app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/account/delete-account")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert!(response.status().is_redirection());
    }

    #[tokio::test]
    async fn closing_the_account_signs_the_person_out_and_shows_the_status_key_once() {
        let f = fixture(false).await;
        f.verify("account").await;
        let (_, _, page) = f.get("/account/delete-account").await;
        assert!(page.contains("is deleted, with 1 report"));
        let scope = scope_of(&page);
        let (status, headers, html) = f
            .post(
                "/ui/account/deletion",
                &[("scope", &scope), ("confirmation", "delete my account")],
            )
            .await;
        assert_eq!(status, StatusCode::OK);
        // The answer that shows the key is never cached, never redirects and clears the browser.
        assert_eq!(headers["cache-control"], "no-store");
        assert!(!headers.contains_key("location"));
        assert_eq!(headers["clear-site-data"], "\"storage\"");
        let cookies: Vec<&str> = headers
            .get_all("set-cookie")
            .iter()
            .map(|value| value.to_str().unwrap())
            .collect();
        assert!(
            cookies
                .iter()
                .any(|cookie| cookie.starts_with("rv_session=;") || cookie.contains("Max-Age=0"))
        );
        assert!(html.contains("Your account is closed"));
        assert!(html.contains("It is not finished yet."));
        let start = html.find("value=\"rvd_").unwrap() + "value=\"".len();
        let token = html[start..start + html[start..].find('"').unwrap()].to_owned();
        assert!(f.access.sign_in("alice@example.test", PASSWORD).is_err());
        // The key is in the page body and nowhere in an address or a header.
        assert!(!format!("{headers:?}").contains(&token));
        assert!(!html.contains(&format!("?token={token}")));
        // The status page takes it in a body, shows what is left and says what a missing key proves.
        let status_form = Request::builder()
            .uri("/account/deletion-status")
            .body(Body::empty())
            .unwrap();
        let (status, headers, html) = f.send(status_form).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers["cache-control"], "no-store");
        assert!(html.contains("name=\"token\""));
        let check = |token: &str| {
            Request::builder()
                .method("POST")
                .uri("/account/deletion-status")
                .header("content-type", "application/x-www-form-urlencoded")
                .body(Body::from(encode(&[("token", token)])))
                .unwrap()
        };
        let (status, headers, html) = f.send(check(&token)).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers["cache-control"], "no-store");
        assert!(html.contains("Still being removed"));
        // While something is pending the key rides in a hidden field, so checking again is one click.
        assert!(html.contains(&format!("name=\"token\" value=\"{token}\"")));
        let (_, _, html) = f.send(check("rvd_not-a-key")).await;
        assert!(html.contains("No record for this key"));
        assert!(!html.contains("rvd_not-a-key"));
        assert!(html.contains("does not prove that everything is gone"));
    }

    #[tokio::test]
    async fn an_organization_with_members_and_no_other_owner_needs_a_named_successor() {
        let f = fixture(true).await;
        f.verify("account").await;
        let (_, _, page) = f.get("/account/delete-account").await;
        assert!(page.contains(&format!("name=\"successor_{}\"", f.org)));
        assert!(page.contains(">Bob</option>"));
        let scope = scope_of(&page);
        // Without a choice the account is not closed, and the page says what to do.
        let (status, _, html) = f
            .post(
                "/ui/account/deletion",
                &[("scope", &scope), ("confirmation", "delete my account")],
            )
            .await;
        assert_ne!(status, StatusCode::OK);
        assert!(html.contains("The account was not closed"));
        assert!(f.access.sign_in("alice@example.test", PASSWORD).is_ok());
        let bob = f
            .access
            .users()
            .into_iter()
            .find(|user| user.email == "bob@example.test")
            .unwrap()
            .id;
        let field = format!("successor_{}", f.org);
        let (status, _, html) = f
            .post(
                "/ui/account/deletion",
                &[
                    ("scope", &scope),
                    ("confirmation", "delete my account"),
                    (&field, &bob),
                ],
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{html}");
        assert!(html.contains("Your account is closed"));
    }
}
