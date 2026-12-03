//! The console setup link, an invitation and a sign-in link over HTTP: each returns its form to
//! a same-origin browser that holds the secret, and works once.
use super::{AppState, auth, build_app};
use crate::access::{Access, OrgRole, Principal, Visibility};
use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
    response::Response,
};
use tower::ServiceExt;

const SERVICE_LEGAL: &str = "https://richview.ai/privacy";

async fn send(
    app: &Router,
    method: &str,
    path: &str,
    session: &str,
    site: &str,
    form: &str,
) -> Response {
    app.clone()
        .oneshot(
            Request::builder()
                .method(method)
                .uri(path)
                .header(header::HOST, "app.test")
                .header(header::ORIGIN, "null")
                .header("sec-fetch-site", site)
                .header(
                    header::COOKIE,
                    format!("{}={session}", auth::SESSION_COOKIE),
                )
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .body(Body::from(form.to_owned()))
                .unwrap(),
        )
        .await
        .unwrap()
}

async fn status(app: &Router, path: &str, session: &str, site: &str, form: &str) -> StatusCode {
    send(app, "POST", path, session, site, form).await.status()
}

async fn text(response: Response) -> String {
    let body = to_bytes(response.into_body(), 16 * 1024 * 1024)
        .await
        .unwrap();
    String::from_utf8(body.to_vec()).unwrap()
}

async fn page(app: &Router, session: &str, path: &str) -> String {
    text(send(app, "GET", path, session, "same-origin", "").await).await
}

fn uncached_and_unreferred(response: &Response) {
    assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
    assert_eq!(response.headers()[header::REFERRER_POLICY], "no-referrer");
}

#[tokio::test]
async fn console_invitation_and_sign_in_links_each_work_once_for_their_person() {
    let dir = tempfile::tempdir().unwrap();
    let access = Access::open(dir.path(), Visibility::Private, None).unwrap();
    let setup = access.start_setup().unwrap().unwrap();
    let app = build_app(AppState {
        storage: crate::storage::FsStorage::new(dir.path()).unwrap(),
        access: access.clone(),
        preview: None,
        public_origin: Some("http://app.test".into()),
        report_origin: Some("http://reports.test".into()),
    });
    let open = |token: &str| format!("token={token}");

    // The plain address explains the link. Only the secret returns the account form.
    let plain = send(&app, "GET", "/start", "", "none", "").await;
    assert_eq!(plain.status(), StatusCode::OK);
    uncached_and_unreferred(&plain);
    let plain = text(plain).await;
    assert!(!plain.contains("setup-password") && !plain.contains(SERVICE_LEGAL));
    let wrong = open("0123456789012345678901234567890123456789012");
    assert_eq!(
        status(&app, "/start", "", "same-origin", &wrong).await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        status(&app, "/start", "", "cross-site", &open(&setup)).await,
        StatusCode::NOT_FOUND
    );
    let form = send(&app, "POST", "/start", "", "same-origin", &open(&setup)).await;
    assert_eq!(form.status(), StatusCode::OK);
    uncached_and_unreferred(&form);
    let form = text(form).await;
    assert!(form.contains(r#"action="/start/setup""#) && form.contains("setup-organization"));
    assert!(!form.contains(SERVICE_LEGAL));

    // A refused request leaves the link usable. The first success ends it.
    let administrator = |password: &str| {
        format!(
            "token={setup}&organization=Field+Studies&name=Morgan+Ellis&email=admin%40example.test&password={password}"
        )
    };
    let password = "local+test+password";
    assert_eq!(
        status(
            &app,
            "/start/setup",
            "",
            "same-origin",
            &administrator("short")
        )
        .await,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        status(
            &app,
            "/start/setup",
            "",
            "cross-site",
            &administrator(password)
        )
        .await,
        StatusCode::FORBIDDEN
    );
    assert!(access.users().is_empty());
    assert_eq!(
        status(
            &app,
            "/start/setup",
            "",
            "same-origin",
            &administrator(password)
        )
        .await,
        StatusCode::SEE_OTHER
    );
    assert_eq!(
        status(&app, "/start", "", "same-origin", &open(&setup)).await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        status(
            &app,
            "/start/setup",
            "",
            "same-origin",
            &administrator(password)
        )
        .await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(access.users().len(), 1);
    assert_eq!(access.operator_organizations()[0].name, "Field Studies");

    // Only an administrator creates an invitation, and the page that shows the link is not kept.
    let (admin, csrf) = access
        .sign_in("admin@example.test", "local test password")
        .unwrap();
    let reader = access
        .create_user(
            "Reader",
            "reader@example.test",
            OrgRole::Reader,
            Some("local test password"),
        )
        .unwrap();
    let (reader, reader_csrf) = access
        .sign_in(&reader.email, "local test password")
        .unwrap();
    let invite = |csrf: &str| format!("email=new%40example.test&role=author&csrf={csrf}");
    let people = "/ui/governance/users";
    assert_eq!(
        status(&app, people, &reader, "same-origin", &invite(&reader_csrf)).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        status(&app, people, &admin, "cross-site", &invite(&csrf)).await,
        StatusCode::FORBIDDEN
    );
    let link_of =
        |page: &str| page.split("http://app.test/start#").nth(1).unwrap()[..43].to_owned();
    let first = send(&app, "POST", people, &admin, "same-origin", &invite(&csrf)).await;
    assert_eq!(first.status(), StatusCode::OK);
    assert_eq!(first.headers()[header::CACHE_CONTROL], "no-store");
    let first = link_of(&text(first).await);

    // The page lists the open invitation. Its form opens from the one filled action.
    let listed = page(&app, &admin, "/governance").await;
    assert!(listed.contains("Invited <span>1</span>") && listed.contains("Expires in 24 h"));
    assert!(listed.contains(r#"href="/governance?invite=1">Invite people</a>"#));
    assert!(!listed.contains(r#"id="invite""#) && !listed.contains(r#"type="password""#));
    assert!(page(&app, &admin, "/governance?invite=1").await.contains(
        r#"<form class="invite" id="invite" method="post" action="/ui/governance/users">"#
    ));

    // Copying the link again makes a new one and ends the first. Withdrawing ends an invitation.
    let again = send(&app, "POST", people, &admin, "same-origin", &invite(&csrf)).await;
    let token = link_of(&text(again).await);
    assert_ne!(token, first);
    assert_eq!(
        status(&app, "/start", "", "same-origin", &open(&first)).await,
        StatusCode::NOT_FOUND
    );
    let other = format!("email=gone%40example.test&role=reader&csrf={csrf}");
    let gone = send(&app, "POST", people, &admin, "same-origin", &other).await;
    let gone = link_of(&text(gone).await);
    let withdraw = "/ui/governance/invitations/withdraw";
    let named = |csrf: &str| format!("email=gone%40example.test&csrf={csrf}");
    assert_eq!(
        status(&app, withdraw, &reader, "same-origin", &named(&reader_csrf)).await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        status(&app, withdraw, &admin, "same-origin", &named(&csrf)).await,
        StatusCode::SEE_OTHER
    );
    assert_eq!(
        status(&app, "/start", "", "same-origin", &open(&gone)).await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        status(&app, withdraw, &admin, "same-origin", &named(&csrf)).await,
        StatusCode::NOT_FOUND
    );

    // The invited person chooses a name and password once.
    let join = send(&app, "POST", "/start", "", "same-origin", &open(&token)).await;
    assert_eq!(join.status(), StatusCode::OK);
    uncached_and_unreferred(&join);
    let join = text(join).await;
    assert!(join.contains(r#"action="/start/join""#) && join.contains("new@example.test"));
    assert!(join.contains("Choose your own password to join Field Studies."));
    assert!(!join.contains("setup-organization") && !join.contains(SERVICE_LEGAL));
    let account = |password: &str| format!("token={token}&name=Alex+Rivera&password={password}");
    let own = "their+own+password";
    assert_eq!(
        status(&app, "/start/join", "", "same-origin", &account("short")).await,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        status(&app, "/start/join", "", "cross-site", &account(own)).await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        status(&app, "/start/join", "", "same-origin", &account(own)).await,
        StatusCode::SEE_OTHER
    );
    assert_eq!(
        status(&app, "/start", "", "same-origin", &open(&token)).await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        status(&app, "/start/join", "", "same-origin", &account(own)).await,
        StatusCode::NOT_FOUND
    );
    let (session, _) = access
        .sign_in("new@example.test", "their own password")
        .unwrap();
    let signed_in = || access.authenticate(None, Some(session.as_str()));
    assert!(matches!(
        signed_in(),
        Principal::User(person) if person.role == OrgRole::Author && person.name == "Alex Rivera"
    ));

    // A sign-in link changes nothing of the person's until they save a new password with it.
    let alex = access
        .users()
        .into_iter()
        .find(|user| user.email == "new@example.test")
        .unwrap();
    access.create_token(&alex.id, "laptop").unwrap();
    let link = format!("/ui/governance/users/{}/sign-in-link", alex.id);
    let only = |csrf: &str| format!("csrf={csrf}");
    assert_eq!(
        status(&app, &link, &reader, "same-origin", &only(&reader_csrf)).await,
        StatusCode::FORBIDDEN
    );
    let made = send(&app, "POST", &link, &admin, "same-origin", &only(&csrf)).await;
    assert_eq!(made.status(), StatusCode::OK);
    assert_eq!(made.headers()[header::CACHE_CONTROL], "no-store");
    let made = text(made).await;
    assert!(made.contains("Sign-in link ready"));
    let secret = link_of(&made);
    assert!(matches!(signed_in(), Principal::User(_)));
    assert_eq!(access.tokens(&alex.id).len(), 1);
    let form = send(&app, "POST", "/start", "", "same-origin", &open(&secret)).await;
    let form = text(form).await;
    assert!(form.contains(r#"action="/start/password""#) && form.contains("new@example.test"));
    assert!(!form.contains("setup-name") && !form.contains(SERVICE_LEGAL));
    let chosen = |password: &str| format!("token={secret}&password={password}");
    let newer = "a+newer+password";
    let save = "/start/password";
    assert_eq!(
        status(&app, save, "", "same-origin", &chosen("short")).await,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        status(&app, save, "", "cross-site", &chosen(newer)).await,
        StatusCode::NOT_FOUND
    );
    assert!(matches!(signed_in(), Principal::User(_)));
    assert_eq!(
        status(&app, save, "", "same-origin", &chosen(newer)).await,
        StatusCode::SEE_OTHER
    );
    assert_eq!(
        status(&app, save, "", "same-origin", &chosen(newer)).await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        status(&app, "/start", "", "same-origin", &open(&secret)).await,
        StatusCode::NOT_FOUND
    );
    assert!(matches!(signed_in(), Principal::Anonymous));
    assert!(access.tokens(&alex.id).is_empty());
    assert!(
        access
            .sign_in("new@example.test", "their own password")
            .is_err()
    );
    access
        .sign_in("new@example.test", "a newer password")
        .unwrap();

    // An administrator no longer types a password or makes a token for someone else.
    for removed in ["password", "tokens"] {
        let path = format!("/ui/governance/users/{}/{removed}", alex.id);
        assert_eq!(
            status(&app, &path, &admin, "same-origin", &only(&csrf)).await,
            StatusCode::NOT_FOUND,
            "{removed}"
        );
    }

    // The trail names people, not their ids.
    let trail = access.read_audit(50);
    for action in [
        "setup.complete",
        "user.invite",
        "user.invite-renew",
        "user.invite-withdraw",
        "user.join",
        "user.sign-in-link",
        "user.password",
    ] {
        assert!(
            trail.iter().any(|event| event["action"] == action),
            "{action}"
        );
    }
    let shown = page(&app, &admin, "/governance").await;
    assert!(shown.contains(r#"<strong title="admin@example.test">Morgan Ellis</strong>"#));
    assert!(shown.contains("Alex Rivera") && !shown.contains(&format!("user:{}", alex.id)));
    // What happened is told in words, with no action code or account id.
    for said in [
        "Finished setup",
        "Invited new@example.test as Author",
        "Made a new invitation link for new@example.test",
        "Withdrew the invitation for gone@example.test",
        "Joined",
        "Made a new sign-in link for Alex Rivera",
        "Chose a new password",
    ] {
        assert!(
            shown.contains(&format!(r#"<span class="quiet">{said}</span>"#)),
            "{said}"
        );
    }
    for code in ["setup.complete", "user."] {
        assert!(
            !shown.contains(&format!(r#"<span class="quiet">{code}"#)),
            "{code}"
        );
    }
    assert!(!shown.contains(&format!(">{}<", alex.id)));
}
