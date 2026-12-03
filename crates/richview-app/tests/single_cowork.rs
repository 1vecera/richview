//! The same pages operate on the existing single-server volume and its flat report addresses.
use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use richview_app::{
    access::{Access, OrgRole, Principal, Visibility},
    server::{AppState, build_app},
    storage::{FsStorage, StoredReport},
};
use serde_json::json;
use tower::ServiceExt;

async fn request(
    app: &Router,
    method: &str,
    path: &str,
    session: &str,
    data: &str,
) -> (StatusCode, String) {
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(method)
                .uri(path)
                .header("host", "app.test")
                .header("origin", "null")
                .header("sec-fetch-site", "same-origin")
                .header("cookie", format!("rv_session={session}"))
                .header("content-type", "application/x-www-form-urlencoded")
                .body(Body::from(data.to_owned()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), 16 * 1024 * 1024)
        .await
        .unwrap();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

#[tokio::test]
async fn members_use_flat_report_links_and_admins_manage_the_single_organization() {
    let dir = tempfile::tempdir().unwrap();
    let storage = FsStorage::new(dir.path()).unwrap();
    let access = Access::open(dir.path(), Visibility::Private, None).unwrap();
    let member = |name: &str, role| {
        let email = format!("{name}@example.test");
        let person = access
            .create_user(name, &email, role, Some("example account password"))
            .unwrap();
        let (cookie, csrf) = access.sign_in(&email, "example account password").unwrap();
        (person, cookie, csrf)
    };
    let (boss, admin, _) = member("admin", OrgRole::Admin);
    let (writer, author, csrf) = member("author", OrgRole::Author);
    let (_, reader, _) = member("reader", OrgRole::Reader);
    for slug in ["quarter", "legacy", "new"] {
        let record: StoredReport = serde_json::from_value(json!({"slug":slug,"version":"1.0.0","source":"# Revenue","html":"<p>Revenue</p>","frontmatter":{"title":slug},"createdAt":"2026-01-01T00:00:00Z"})).unwrap();
        storage.put_version(record).unwrap();
    }
    let writer_id = writer.id.clone();
    access.claim(|| Principal::User(writer), "quarter").unwrap();
    let app = build_app(AppState {
        access: access.clone(),
        storage,
        preview: None,
        public_origin: Some("http://app.test".into()),
        report_origin: Some("http://reports.test".into()),
    });
    // Every row opens the report; the editor is an experiment nobody has turned on yet.
    let library = request(&app, "GET", "/", &author, "").await;
    assert_eq!(library.0, StatusCode::OK);
    assert!(library.1.contains(r#"href="/r/quarter""#));
    assert!(!library.1.contains("/edit"));
    assert!(library.1.contains(r#"href="/new-report""#));
    let agent = request(&app, "GET", "/new-report", &author, "").await.1;
    assert!(agent.contains("Ask your agent"));
    assert!(agent.contains(
        r#"richview publish &lt;its folder&gt; <span class="nb">--server</span> http://app.test"#
    ));
    let off = request(&app, "GET", "/reports/quarter/edit", &author, "").await;
    assert_eq!(off.0, StatusCode::SEE_OTHER);
    let quarter = request(&app, "GET", "/reports/quarter", &author, "")
        .await
        .1;
    assert!(quarter.contains("Change this report"));
    assert!(quarter.contains(
        r#"<span class="nb">--slug</span> quarter <span class="nb">--server</span> http://app.test"#
    ));
    assert!(!quarter.contains(r#"href="/reports/quarter/edit""#));
    // The switch is a form on Account; turned on, Edit appears for what the person may edit.
    let account = request(&app, "GET", "/account", &author, "").await.1;
    assert!(account.contains(r#"role="switch" aria-checked="false""#));
    assert_eq!(
        request(
            &app,
            "POST",
            "/ui/account/editing",
            &author,
            &format!("editing=on&csrf={csrf}")
        )
        .await
        .0,
        StatusCode::SEE_OTHER
    );
    assert!(access.editing(&writer_id));
    assert!(!access.editing(&boss.id));
    let library = request(&app, "GET", "/", &author, "").await;
    assert!(library.1.contains(r#"href="/r/quarter""#));
    assert!(library.1.contains(r#"href="/reports/quarter/edit""#));
    let existing = request(&app, "GET", "/reports/new", &admin, "").await;
    assert_eq!(existing.0, StatusCode::OK);
    assert!(existing.1.contains("http://reports.test/r/new"));
    assert_eq!(access.report_access("new").unwrap().owner_name, "Server");
    assert!(!library.1.contains(r#"href="/reports/legacy/edit""#));
    let admin_library = request(&app, "GET", "/", &admin, "").await.1;
    assert!(!admin_library.contains(r#"href="/reports/legacy/edit""#));
    access.set_editing(&boss.id, true).unwrap();
    let admin_library = request(&app, "GET", "/", &admin, "").await.1;
    assert!(admin_library.contains(r#"href="/reports/legacy/edit""#));
    assert!(admin_library.contains(r#"href="/governance""#));
    assert!(
        request(&app, "GET", "/governance", &admin, "")
            .await
            .1
            .contains("Audit trail")
    );
    assert_eq!(
        request(&app, "GET", "/governance", &reader, "").await.0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        request(&app, "GET", "/reports/quarter", &reader, "")
            .await
            .0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        request(&app, "GET", "/reports/quarter/edit", &author, "")
            .await
            .0,
        StatusCode::OK
    );
    let sharing = request(&app, "GET", "/reports/quarter", &author, "")
        .await
        .1;
    assert!(sharing.contains("someone with an account on this server"));
    assert!(!sharing.contains("They get a mail"));
    let data = format!("email=reader%40example.test&role=viewer&csrf={csrf}");
    let cross_site = Request::post("/ui/reports/quarter/people")
        .header("host", "app.test")
        .header("origin", "null")
        .header("sec-fetch-site", "cross-site")
        .header("cookie", format!("rv_session={author}"))
        .header("content-type", "application/x-www-form-urlencoded")
        .body(Body::from(data.clone()))
        .unwrap();
    assert_eq!(
        app.clone().oneshot(cross_site).await.unwrap().status(),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        request(&app, "POST", "/ui/reports/quarter/people", &author, &data)
            .await
            .0,
        StatusCode::SEE_OTHER
    );
    let library = request(&app, "GET", "/", &reader, "").await.1;
    assert!(library.contains(r#"href="/r/quarter""#));
    assert!(!library.contains("/edit"));
    assert!(!library.contains(r#"href="/new-report""#));
    assert!(
        request(&app, "GET", "/?show=shared", &reader, "")
            .await
            .1
            .contains(r#"href="/r/quarter""#)
    );
    assert_eq!(
        request(&app, "GET", "/reports/quarter/edit", &reader, "")
            .await
            .0,
        StatusCode::SEE_OTHER
    );
    let page = request(&app, "GET", "/reports/quarter", &reader, "").await;
    assert_eq!(page.0, StatusCode::OK);
    assert!(page.1.contains("http://reports.test/r/quarter"));
    assert!(!page.1.contains(r#"action="/ui/share/quarter""#));
    assert!(
        access
            .read_audit(50)
            .iter()
            .any(|event| event["action"] == "report.share")
    );
    assert_eq!(
        request(&app, "POST", "/ui/orgs", &admin, "").await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        request(&app, "GET", "/sign-up", &admin, "").await.0,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn sign_up_organizations_and_provider_sign_in_exist_only_on_the_hosted_service() {
    use richview_app::server::routes::{hosted_specs, specs};
    let single: Vec<_> = specs()
        .iter()
        .map(|spec| (spec.method, spec.path))
        .collect();
    let service = [
        "/sign-up",
        "/forgot",
        "/link/",
        "/sign-in/",
        "/members",
        "/ui/sign-up",
        "/ui/forgot",
        "/ui/link/",
        "/ui/organization",
        "/ui/orgs",
        "/ui/invitations/",
        "/ui/connections/",
    ];
    let hosted_only: Vec<_> = hosted_specs()
        .iter()
        .map(|spec| (spec.method, spec.path))
        .filter(|route| !single.contains(route))
        .filter(|(_, path)| service.iter().any(|prefix| path.starts_with(prefix)))
        .collect();
    for route in [
        ("GET", "/sign-up"),
        ("POST", "/ui/sign-up"),
        ("POST", "/ui/forgot"),
        ("GET", "/sign-in/{provider}"),
        ("GET", "/members"),
        ("POST", "/ui/orgs"),
        ("POST", "/ui/orgs/{org}/invitations"),
    ] {
        assert!(hosted_only.contains(&route), "{route:?}");
    }
    let dir = tempfile::tempdir().unwrap();
    let access = Access::open(dir.path(), Visibility::Private, None).unwrap();
    access
        .create_user(
            "admin",
            "admin@example.test",
            OrgRole::Admin,
            Some("example account password"),
        )
        .unwrap();
    let (admin, _) = access
        .sign_in("admin@example.test", "example account password")
        .unwrap();
    let app = build_app(AppState {
        storage: FsStorage::new(dir.path()).unwrap(),
        access,
        preview: None,
        public_origin: Some("http://app.test".into()),
        report_origin: Some("http://reports.test".into()),
    });
    for (method, pattern) in hosted_only {
        let path = pattern
            .split('/')
            .map(|part| {
                if part.starts_with('{') {
                    "example"
                } else {
                    part
                }
            })
            .collect::<Vec<_>>()
            .join("/");
        for session in ["", admin.as_str()] {
            // A form post without a session goes back to sign-in before any route is tried.
            let expected = if session.is_empty() && method == "POST" && path.starts_with("/ui/") {
                StatusCode::SEE_OTHER
            } else {
                StatusCode::NOT_FOUND
            };
            assert_eq!(
                request(&app, method, &path, session, "").await.0,
                expected,
                "{method} {pattern}"
            );
        }
    }
}

#[tokio::test]
async fn immutable_assets_allow_only_the_sandboxed_report_origin() {
    let dir = tempfile::tempdir().unwrap();
    let storage = FsStorage::new(dir.path()).unwrap();
    storage
        .keep_runtime("0123456789abcdef", "export {};", b"wasm")
        .unwrap();
    let app = richview_app::server::build_report_app(AppState {
        storage,
        access: Access::open(dir.path(), Visibility::Private, None).unwrap(),
        preview: None,
        public_origin: Some("http://app.test".into()),
        report_origin: Some("http://reports.test".into()),
    });
    for origin in [None, Some("http://elsewhere.test"), Some("null")] {
        let mut request = Request::builder()
            .uri("/_rv/0123456789abcdef.js")
            .header("host", "reports.test");
        if let Some(origin) = origin {
            request = request.header("origin", origin);
        }
        let response = app
            .clone()
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let headers = response.headers();
        assert!(
            headers["cache-control"]
                .to_str()
                .unwrap()
                .contains("immutable")
        );
        assert_eq!(headers["vary"], "Origin");
        assert_eq!(
            headers
                .get("access-control-allow-origin")
                .map(|value| value.to_str().unwrap()),
            origin.filter(|value| *value == "null")
        );
    }
}

#[test]
fn an_incomplete_oidc_configuration_fails_before_setup_and_keeps_the_secret_out_of_output() {
    let dir = tempfile::tempdir().unwrap();
    let marker = "local-oidc-secret-fixture";
    for help in [false, true] {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_richview"));
        command
            .args(["server", "--data-dir"])
            .arg(dir.path())
            .env("RICHVIEW_OIDC_CLIENT_SECRET", marker)
            .env_remove("RICHVIEW_OIDC_ISSUER")
            .env_remove("RICHVIEW_OIDC_CLIENT_ID");
        if help {
            command.arg("--help");
        }
        let output = command.output().unwrap();
        assert_eq!(output.status.success(), help);
        let printed = [output.stdout, output.stderr].concat();
        let text = String::from_utf8_lossy(&printed);
        assert!(!text.contains(marker));
        assert!(!text.contains("/start#"));
        assert!(text.contains(if help {
            "--oidc-client-secret"
        } else {
            "OIDC requires issuer"
        }));
    }
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

/// Report pages run their authors' content, so no start puts them on the app's origin: the two
/// addresses come together, on different host names, and a server reachable beyond this machine
/// needs the report origin named.
#[test]
fn a_server_never_starts_with_reports_on_the_apps_origin() {
    let dir = tempfile::tempdir().unwrap();
    for (options, refusal) in [
        (
            &["--public-url", "https://cowork.test"][..],
            "--public-url needs --report-origin",
        ),
        (
            &["--report-origin", "https://reports.test"][..],
            "--report-origin needs --public-url",
        ),
        (
            &[
                "--public-url",
                "https://cowork.test",
                "--report-origin",
                "https://COWORK.test/",
            ][..],
            "--report-origin must differ from --public-url",
        ),
        (
            &[
                "--public-url",
                "https://cowork.test",
                "--report-origin",
                "https://cowork.test:8443",
            ][..],
            "--report-origin needs a different host name",
        ),
        (
            &["--bind", "0.0.0.0", "--port", "0", "--report-port", "0"][..],
            "--report-origin is required when the server listens beyond loopback",
        ),
    ] {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_richview"))
            .args(["server", "--data-dir"])
            .arg(dir.path())
            .args(options)
            .env_remove("RICHVIEW_HOSTED")
            .env_remove("RICHVIEW_BIND")
            .env_remove("RICHVIEW_PUBLIC_URL")
            .env_remove("RICHVIEW_REPORT_ORIGIN")
            .env_remove("RICHVIEW_REPORT_PORT")
            .env_remove("PORT")
            .output()
            .unwrap();
        assert!(!output.status.success(), "{options:?}");
        let printed = [output.stdout, output.stderr].concat();
        let text = String::from_utf8_lossy(&printed);
        assert!(text.contains(refusal), "{options:?}: {text}");
        assert!(!text.contains("/start#"), "{options:?}");
    }
}
