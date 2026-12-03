//! A local issuer exercises discovery, JWKS, a PKCE code exchange and signed ID tokens.
use super::*;
use axum::{
    Json, Router,
    body::Body,
    http::Request,
    routing::{get, post},
};
use base64::{
    Engine as _,
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
};
use ring::{
    rand::SystemRandom,
    signature::{Ed25519KeyPair, KeyPair},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::sync::Arc;
use tower::ServiceExt;

#[derive(Clone)]
struct Issuer {
    origin: String,
    key: Arc<Ed25519KeyPair>,
    codes: Arc<Mutex<BTreeMap<String, BTreeMap<String, String>>>>,
    /// How often the app read the discovery document.
    reads: Arc<std::sync::atomic::AtomicUsize>,
}

async fn metadata(State(i): State<Issuer>) -> Json<Value> {
    i.reads.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    Json(json!({
        "issuer": i.origin, "authorization_endpoint": format!("{}/authorize", i.origin),
        "jwks_uri": format!("{}/keys", i.origin), "token_endpoint": format!("{}/token", i.origin),
        "response_types_supported": ["code"], "subject_types_supported": ["public"],
        "id_token_signing_alg_values_supported": ["EdDSA"]
    }))
}

async fn keys(State(i): State<Issuer>) -> Json<Value> {
    Json(
        json!({"keys":[{"kty":"OKP","kid":"fixture","crv":"Ed25519","alg":"EdDSA","use":"sig","x":URL_SAFE_NO_PAD.encode(i.key.public_key().as_ref())}]}),
    )
}

async fn authorize(
    State(i): State<Issuer>,
    Query(params): Query<BTreeMap<String, String>>,
) -> Response {
    assert_eq!(params["code_challenge_method"], "S256");
    let code = CsrfToken::new_random().secret().clone();
    let mut target = reqwest::Url::parse(&params["redirect_uri"]).unwrap();
    target
        .query_pairs_mut()
        .append_pair("state", &params["state"])
        .append_pair("code", &code);
    i.codes.lock().unwrap().insert(code, params);
    Redirect::to(target.as_str()).into_response()
}

async fn token(
    State(i): State<Issuer>,
    headers: HeaderMap,
    Form(form): Form<BTreeMap<String, String>>,
) -> Response {
    let Some(request) = i.codes.lock().unwrap().remove(&form["code"]) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    assert_eq!(
        headers[header::AUTHORIZATION],
        format!("Basic {}", STANDARD.encode("test-client:test-secret"))
    );
    assert_eq!(
        URL_SAFE_NO_PAD.encode(Sha256::digest(form["code_verifier"].as_bytes())),
        request["code_challenge"]
    );
    assert_eq!(form["redirect_uri"], request["redirect_uri"]);
    let time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let claims = json!({"iss":i.origin,"sub":"local-subject","aud":request.get("test_audience").map_or("test-client",String::as_str),"iat":time,"exp":time+300,"nonce":request["nonce"]});
    let jwt = format!(
        "{}.{}",
        URL_SAFE_NO_PAD.encode(br#"{"alg":"EdDSA","kid":"fixture"}"#),
        URL_SAFE_NO_PAD.encode(claims.to_string())
    );
    let sig = URL_SAFE_NO_PAD.encode(i.key.sign(jwt.as_bytes()));
    Json(json!({"token_type":"Bearer","access_token":"fixture-access","id_token":format!("{jwt}.{sig}")})).into_response()
}

async fn local_issuer() -> (Issuer, tokio::task::JoinHandle<()>) {
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", 0))
        .await
        .unwrap();
    let private = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new()).unwrap();
    let issuer = Issuer {
        origin: format!("http://{}", listener.local_addr().unwrap()),
        key: Arc::new(Ed25519KeyPair::from_pkcs8(private.as_ref()).unwrap()),
        codes: Default::default(),
        reads: Default::default(),
    };
    let routes = Router::new()
        .route("/.well-known/openid-configuration", get(metadata))
        .route("/keys", get(keys))
        .route("/authorize", get(authorize))
        .route("/token", post(token))
        .with_state(issuer.clone());
    (
        issuer,
        tokio::spawn(async move { axum::serve(listener, routes).await.unwrap() }),
    )
}

async fn app_request(app: &Router, method: &str, uri: &str, cookies: &str, form: &str) -> Response {
    app.clone()
        .oneshot(
            Request::builder()
                .method(method)
                .uri(uri)
                .header(header::HOST, "localhost")
                .header(header::COOKIE, cookies)
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .body(Body::from(form.to_owned()))
                .unwrap(),
        )
        .await
        .unwrap()
}

/// Where a started flow sends the browser, and the cookie that binds the answer to it.
fn started(start: &Response) -> (String, String) {
    let location = if start.status() == StatusCode::OK {
        start.headers()["refresh"]
            .to_str()
            .unwrap()
            .strip_prefix("0; url=")
            .unwrap()
    } else {
        assert_eq!(start.status(), StatusCode::SEE_OTHER);
        start.headers()[header::LOCATION].to_str().unwrap()
    };
    let binding = start.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap();
    (location.to_owned(), binding.to_owned())
}

async fn flow(
    app: &Router,
    client: &reqwest::Client,
    start: Response,
    session: &str,
    audience: Option<&str>,
) -> (Response, String, String) {
    let (location, binding) = started(&start);
    let binding = binding.as_str();
    let mut url = reqwest::Url::parse(&location).unwrap();
    if let Some(value) = audience {
        url.query_pairs_mut().append_pair("test_audience", value);
    }
    let auth = client.get(url).send().await.unwrap();
    let callback = reqwest::Url::parse(auth.headers()[header::LOCATION].to_str().unwrap()).unwrap();
    let page = app_request(
        app,
        "GET",
        &format!("{}?{}", callback.path(), callback.query().unwrap()),
        binding,
        "",
    )
    .await;
    let next = page.headers()["refresh"]
        .to_str()
        .unwrap()
        .strip_prefix("0; url=")
        .unwrap()
        .to_owned();
    let cookies = format!("{session}; {binding}");
    let result = app_request(app, "GET", &next, &cookies, "").await;
    (result, next, cookies)
}

#[tokio::test]
async fn local_account_connects_and_signs_in_through_the_configured_issuer() {
    let (issuer, server) = local_issuer().await;
    let dir = tempfile::tempdir().unwrap();
    let storage = crate::storage::FsStorage::new(dir.path()).unwrap();
    let mut access =
        crate::access::Access::open(dir.path(), crate::access::Visibility::Private, None).unwrap();
    access.oidc = Some(Arc::new(
        Provider::new(
            issuer.origin,
            "test-client".into(),
            "test-secret".into(),
            "http://localhost",
        )
        .unwrap(),
    ));
    let user = access
        .create_user(
            "Reader",
            "reader@example.test",
            crate::access::OrgRole::Reader,
            Some("local test password"),
        )
        .unwrap();
    let (cookie, csrf) = access.sign_in(&user.email, "local test password").unwrap();
    let session = format!("{}={cookie}", auth::SESSION_COOKIE);
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();
    let app = crate::server::build_app(AppState {
        access: access.clone(),
        storage,
        preview: None,
        public_origin: Some("http://localhost".into()),
        report_origin: None,
    });
    let start = || app_request(&app, "GET", "/oidc/sign-in", "", "");
    assert_eq!(
        flow(&app, &client, start().await, "", None)
            .await
            .0
            .status(),
        StatusCode::UNAUTHORIZED
    );
    let connect = app_request(
        &app,
        "POST",
        "/oidc/connect",
        &session,
        &format!("csrf={csrf}"),
    )
    .await;
    assert_eq!(
        flow(&app, &client, connect, &session, None)
            .await
            .0
            .headers()[header::LOCATION],
        "/account"
    );
    assert_eq!(
        flow(&app, &client, start().await, "", Some("another-client"))
            .await
            .0
            .status(),
        StatusCode::UNAUTHORIZED
    );
    let (result, replay, cookies) = flow(&app, &client, start().await, "", None).await;
    assert_eq!(result.status(), StatusCode::SEE_OTHER);
    let issued = result.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .split_once('=')
        .unwrap()
        .1;
    assert!(
        matches!(access.authenticate(None,Some(issued)),crate::access::Principal::User(person) if person.id == user.id && person.role == crate::access::OrgRole::Reader)
    );
    assert_eq!(
        app_request(&app, "GET", &replay, &cookies, "")
            .await
            .status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        app_request(
            &app,
            "POST",
            "/oidc/disconnect",
            &session,
            &format!("csrf={csrf}")
        )
        .await
        .status(),
        StatusCode::SEE_OTHER
    );
    assert_eq!(
        flow(&app, &client, start().await, "", None)
            .await
            .0
            .status(),
        StatusCode::UNAUTHORIZED
    );
    server.abort();
}

/// A single server with one signed-in reader and the local issuer configured.
struct Single {
    app: Router,
    provider: Arc<Provider>,
    session: String,
    token: String,
    csrf: String,
    reads: Arc<std::sync::atomic::AtomicUsize>,
    issuer: tokio::task::JoinHandle<()>,
    _data: tempfile::TempDir,
}

impl Single {
    async fn start() -> Self {
        let (issuer, server) = local_issuer().await;
        let reads = issuer.reads.clone();
        let dir = tempfile::tempdir().unwrap();
        let storage = crate::storage::FsStorage::new(dir.path()).unwrap();
        let mut access =
            crate::access::Access::open(dir.path(), crate::access::Visibility::Private, None)
                .unwrap();
        let provider = Arc::new(
            Provider::new(
                issuer.origin,
                "test-client".into(),
                "test-secret".into(),
                "http://localhost",
            )
            .unwrap(),
        );
        access.oidc = Some(provider.clone());
        let user = access
            .create_user(
                "Reader",
                "reader@example.test",
                crate::access::OrgRole::Reader,
                Some("local test password"),
            )
            .unwrap();
        let token = access.create_token(&user.id, "test").unwrap().1;
        let (cookie, csrf) = access.sign_in(&user.email, "local test password").unwrap();
        Self {
            app: crate::server::build_app(AppState {
                access,
                storage,
                preview: None,
                public_origin: Some("http://localhost".into()),
                report_origin: None,
            }),
            provider,
            session: format!("{}={cookie}", auth::SESSION_COOKIE),
            token,
            csrf,
            reads,
            issuer: server,
            _data: dir,
        }
    }

    fn waiting(&self) -> usize {
        self.provider.pending.lock().unwrap().len()
    }
}

/// The `state` a started flow asked the provider to return.
fn state_of(location: &str) -> String {
    reqwest::Url::parse(location)
        .unwrap()
        .query_pairs()
        .find(|(name, _)| name == "state")
        .unwrap()
        .1
        .into_owned()
}

#[tokio::test]
async fn a_provider_answer_without_a_code_ends_the_flow_and_returns_to_its_starting_page() {
    let single = Single::start().await;
    let app = &single.app;
    for (connecting, page) in [(false, "/?m="), (true, "/account?m=")] {
        let start = if connecting {
            let form = format!("csrf={}", single.csrf);
            app_request(app, "POST", "/oidc/connect", &single.session, &form).await
        } else {
            app_request(app, "GET", "/oidc/sign-in", "", "").await
        };
        let (location, binding) = started(&start);
        assert_eq!(single.waiting(), 1);
        // An answer that does not name this browser's flow leaves it waiting.
        let foreign = "/oidc/callback?error=access_denied&state=another";
        let other = app_request(app, "GET", foreign, &binding, "").await;
        assert_eq!(other.status(), StatusCode::OK);
        assert_eq!(single.waiting(), 1);
        let answer = format!(
            "/oidc/callback?error=access_denied&state={}",
            state_of(&location)
        );
        let declined = app_request(app, "GET", &answer, &binding, "").await;
        assert_eq!(declined.status(), StatusCode::OK);
        let next = declined.headers()["refresh"].to_str().unwrap().to_owned();
        assert!(
            next.starts_with(&format!("0; url={page}Organization")),
            "{next}"
        );
        assert_eq!(single.waiting(), 0);
        let body = axum::body::to_bytes(declined.into_body(), 16 * 1024 * 1024)
            .await
            .unwrap();
        let body = String::from_utf8_lossy(&body);
        assert!(body.contains("Organization sign-in was not completed."));
        assert!(!body.contains("https://richview.ai/privacy"));
    }
    single.issuer.abort();
}

#[tokio::test]
async fn an_answer_counts_only_from_the_browser_that_started_and_with_its_state() {
    let single = Single::start().await;
    let app = &single.app;
    let start = app_request(app, "GET", "/oidc/sign-in", "", "").await;
    let (location, binding) = started(&start);
    let finish = format!("/oidc/finish?state={}&code=any", state_of(&location));
    // Another browser holds no binding cookie, so the flow stays with the one that started it.
    let elsewhere = app_request(app, "GET", &finish, "", "").await;
    assert_eq!(elsewhere.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(single.waiting(), 1);
    // The right browser with another state ends its flow, and the flow cannot be resumed.
    let other = "/oidc/finish?state=another&code=any";
    let mismatched = app_request(app, "GET", other, &binding, "").await;
    assert_eq!(mismatched.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(single.waiting(), 0);
    let late = app_request(app, "GET", &finish, &binding, "").await;
    assert_eq!(late.status(), StatusCode::UNAUTHORIZED);
    single.issuer.abort();
}

#[tokio::test]
async fn waiting_sign_ins_share_one_reading_of_the_provider() {
    let single = Single::start().await;
    // More starts than one browser makes, none answered: each keeps only its own secrets.
    for _ in 0..300 {
        let start = app_request(&single.app, "GET", "/oidc/sign-in", "", "").await;
        assert_eq!(start.status(), StatusCode::SEE_OTHER);
    }
    assert_eq!(single.waiting(), 300);
    assert_eq!(single.reads.load(std::sync::atomic::Ordering::Relaxed), 1);
    single.issuer.abort();
}

#[tokio::test]
async fn oidc_forms_require_a_session_before_reading_the_body() {
    let single = Single::start().await;
    for path in ["/oidc/connect", "/oidc/disconnect"] {
        for (cookie, expected) in [
            ("", StatusCode::SEE_OTHER),
            (&*single.session, StatusCode::UNSUPPORTED_MEDIA_TYPE),
        ] {
            let response = single
                .app
                .clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri(path)
                        .header(header::HOST, "localhost")
                        .header(header::COOKIE, cookie)
                        .header(header::CONTENT_TYPE, "application/json")
                        .body(Body::from("{}"))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status(), expected, "{path}");
        }
        let response = single
            .app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(path)
                    .header(header::HOST, "localhost")
                    .header(header::AUTHORIZATION, format!("Bearer {}", single.token))
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from("{}"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{path}");
    }
    single.issuer.abort();
}
