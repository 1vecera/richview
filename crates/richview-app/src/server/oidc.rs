//! A self-hosted organization's configured identity provider. Linking requires a signed-in
//! local account and the provider's proof. Email addresses never identify a returning subject.
use super::{AppState, api_error, auth, ui};
use axum::{
    Form,
    extract::{Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Redirect, Response},
};
use openidconnect::{
    AuthType, AuthorizationCode, ClientId, ClientSecret, CsrfToken, EndpointMaybeSet,
    EndpointNotSet, EndpointSet, IssuerUrl, Nonce, PkceCodeChallenge, PkceCodeVerifier,
    RedirectUrl, TokenResponse,
    core::{CoreAuthenticationFlow, CoreClient, CoreClientAuthMethod, CoreProviderMetadata},
};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

type Client = CoreClient<
    EndpointSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointMaybeSet,
    EndpointMaybeSet,
>;
const LIFETIME: Duration = Duration::from_secs(300);
/// As many waiting flows as the hosted service's provider sign-in keeps.
const MAX_PENDING: usize = 10_000;

struct Pending {
    client: Arc<Client>,
    nonce: Nonce,
    verifier: PkceCodeVerifier,
    state: CsrfToken,
    person: Option<String>,
    next: String,
    until: Instant,
}

pub(crate) struct Provider {
    issuer: IssuerUrl,
    id: ClientId,
    secret: ClientSecret,
    redirect: RedirectUrl,
    http: reqwest::Client,
    pending: Mutex<BTreeMap<String, Pending>>,
    /// The provider's endpoints and keys with the time they were read. Flows share them, so a
    /// waiting flow holds only its own secrets.
    discovered: Mutex<Option<(Instant, Arc<Client>)>>,
    discovery: tokio::sync::Semaphore,
}

impl Provider {
    pub(crate) fn new(
        issuer: String,
        id: String,
        secret: String,
        app: &str,
    ) -> Result<Self, String> {
        let url = reqwest::Url::parse(&issuer).map_err(|_| "Invalid OIDC issuer URL")?;
        if !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
            || (url.scheme() != "https"
                && !(crate::social::is_loopback_origin(app)
                    && crate::social::is_loopback_origin(&url.origin().ascii_serialization())))
        {
            return Err(
                "OIDC requires an HTTPS issuer, or a loopback issuer for a local app".into(),
            );
        }
        if !app.starts_with("https://") && !crate::social::is_loopback_origin(app) {
            return Err("OIDC requires an HTTPS app origin".into());
        }
        if id.is_empty() || secret.is_empty() {
            return Err("Missing OIDC client credentials".into());
        }
        Ok(Self {
            issuer: IssuerUrl::new(issuer).map_err(|_| "Invalid OIDC issuer")?,
            id: ClientId::new(id),
            secret: ClientSecret::new(secret),
            redirect: RedirectUrl::new(format!("{}/oidc/callback", app.trim_end_matches('/')))
                .map_err(|_| "Invalid OIDC callback")?,
            http: reqwest::Client::builder()
                .https_only(url.scheme() == "https")
                .redirect(reqwest::redirect::Policy::none())
                .timeout(Duration::from_secs(10))
                .build()
                .map_err(|_| "Cannot create OIDC client")?,
            pending: Mutex::default(),
            discovered: Mutex::default(),
            discovery: tokio::sync::Semaphore::new(4),
        })
    }

    pub(crate) fn identity_source(&self) -> String {
        format!("oidc:{}", self.issuer.as_str())
    }

    fn fresh_client(&self) -> Option<Arc<Client>> {
        self.discovered
            .lock()
            .ok()?
            .as_ref()
            .filter(|(read, _)| read.elapsed() < LIFETIME)
            .map(|(_, client)| client.clone())
    }

    /// Read the provider's endpoints and keys, at most once in a flow's lifetime.
    async fn client(&self) -> Result<Arc<Client>, Response> {
        if let Some(client) = self.fresh_client() {
            return Ok(client);
        }
        let _permit = self
            .discovery
            .try_acquire()
            .map_err(|_| api_error(StatusCode::TOO_MANY_REQUESTS, "Sign-in is busy."))?;
        let metadata = CoreProviderMetadata::discover_async(self.issuer.clone(), &self.http)
            .await
            .map_err(|_| unavailable())?;
        let endpoint_ok = |url: &reqwest::Url| {
            url.scheme() == "https"
                || (self.issuer.url().scheme() == "http"
                    && crate::social::is_loopback_origin(&url.origin().ascii_serialization()))
        };
        if !endpoint_ok(metadata.authorization_endpoint().url())
            || !metadata
                .token_endpoint()
                .is_some_and(|endpoint| endpoint_ok(endpoint.url()))
        {
            return Err(unavailable());
        }
        let auth_type = match metadata.token_endpoint_auth_methods_supported() {
            None => AuthType::BasicAuth,
            Some(methods) if methods.contains(&CoreClientAuthMethod::ClientSecretBasic) => {
                AuthType::BasicAuth
            }
            Some(methods) if methods.contains(&CoreClientAuthMethod::ClientSecretPost) => {
                AuthType::RequestBody
            }
            _ => return Err(unavailable()),
        };
        let client = Arc::new(
            CoreClient::from_provider_metadata(
                metadata,
                self.id.clone(),
                Some(self.secret.clone()),
            )
            .set_auth_type(auth_type)
            .set_redirect_uri(self.redirect.clone()),
        );
        *self.discovered.lock().map_err(|_| unavailable())? =
            Some((Instant::now(), client.clone()));
        Ok(client)
    }

    async fn start(&self, person: Option<String>, next: String) -> Result<Response, Response> {
        let client = self.client().await?;
        let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
        let (url, state, nonce) = client
            .authorize_url(
                CoreAuthenticationFlow::AuthorizationCode,
                CsrfToken::new_random,
                Nonce::new_random,
            )
            .set_pkce_challenge(challenge)
            .url();
        let binding = CsrfToken::new_random();
        let mut pending = self.pending.lock().map_err(|_| unavailable())?;
        pending.retain(|_, flow| flow.until > Instant::now());
        if pending.len() >= MAX_PENDING {
            return Err(api_error(
                StatusCode::TOO_MANY_REQUESTS,
                "Too many sign-ins in progress.",
            ));
        }
        let connecting = person.is_some();
        pending.insert(
            binding.secret().clone(),
            Pending {
                client,
                nonce,
                verifier,
                state,
                person,
                next,
                until: Instant::now() + LIFETIME,
            },
        );
        drop(pending);
        // Chromium applies form-action to a POST redirect. A document navigates to the issuer
        // without requiring the account page to allow forms on another origin.
        let mut response = if connecting {
            ui::moving_on_local(
                "Connect organization sign-in",
                "Continue to your identity provider.",
                url.as_str(),
            )
        } else {
            Redirect::to(url.as_str()).into_response()
        };
        let secure = if self.redirect.url().scheme() == "https" {
            "; Secure"
        } else {
            ""
        };
        let cookie = format!(
            "rv_oidc={}; HttpOnly; SameSite=Lax; Path=/oidc; Max-Age=300{secure}",
            binding.secret()
        );
        response.headers_mut().insert(
            header::SET_COOKIE,
            cookie.parse().map_err(|_| unavailable())?,
        );
        Ok(response)
    }

    async fn complete(
        &self,
        state: &AppState,
        headers: &HeaderMap,
        reply: Reply,
    ) -> Result<Response, Response> {
        let binding = auth::cookie(headers, "rv_oidc").ok_or_else(refused)?;
        let flow = self
            .pending
            .lock()
            .map_err(|_| unavailable())?
            .remove(&binding)
            .ok_or_else(refused)?;
        if flow.until <= Instant::now() || flow.state.secret() != &reply.state {
            return Err(refused());
        }
        let tokens = flow
            .client
            .exchange_code(AuthorizationCode::new(reply.code))
            .map_err(|_| refused())?
            .set_pkce_verifier(flow.verifier)
            .request_async(&self.http)
            .await
            .map_err(|_| refused())?;
        let id = tokens.id_token().ok_or_else(refused)?;
        let verifier = flow.client.id_token_verifier();
        let claims = id.claims(&verifier, &flow.nonce).map_err(|_| refused())?;
        if claims
            .authorized_party()
            .is_some_and(|party| party != &self.id)
        {
            return Err(refused());
        }
        let subject = claims.subject().as_str().to_owned();
        let issuer = self.identity_source();
        if let Some(person) = flow.person {
            let identity = crate::access::Identity {
                provider: issuer,
                subject,
                label: "Organization sign-in".into(),
                connected: String::new(),
            };
            state
                .access
                .join_identity(|| auth::caller(state, headers).principal, &person, identity)
                .map_err(|_| refused())?;
            let _ = state.access.audit(
                &auth::caller(state, headers).principal,
                "oidc.connect",
                "",
                true,
            );
            return Ok(Redirect::to("/account").into_response());
        }
        let session = state
            .access
            .sign_in_identity(&issuer, &subject)
            .map_err(|_| refused())?;
        let _ = state.access.audit(
            &crate::access::Principal::User(session.user),
            "oidc.sign-in",
            "",
            true,
        );
        let mut response = Redirect::to(&flow.next).into_response();
        response.headers_mut().insert(
            header::SET_COOKIE,
            auth::session_cookie(state, &session.cookie, 12 * 3600)
                .parse()
                .map_err(|_| unavailable())?,
        );
        Ok(response)
    }
}

fn refused() -> Response {
    api_error(
        StatusCode::UNAUTHORIZED,
        "Organization sign-in could not be confirmed. Sign in locally to connect your account.",
    )
}
fn unavailable() -> Response {
    api_error(
        StatusCode::SERVICE_UNAVAILABLE,
        "The identity provider is unavailable.",
    )
}

#[derive(serde::Deserialize)]
pub struct Destination {
    #[serde(default)]
    next: String,
}

pub async fn start(State(state): State<AppState>, Query(query): Query<Destination>) -> Response {
    let Some(provider) = &state.access.oidc else {
        return auth::not_found();
    };
    provider
        .start(None, ui::safe_next(&query.next).unwrap_or("/").to_owned())
        .await
        .unwrap_or_else(|response| response)
}

pub async fn connect(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<ui::CsrfForm>,
) -> Response {
    let Some(provider) = &state.access.oidc else {
        return auth::not_found();
    };
    let caller = match ui::form_caller(&state, &headers, &form.csrf) {
        Ok(caller) => caller,
        Err(response) => return response,
    };
    let crate::access::Principal::User(user) = caller.principal else {
        return refused();
    };
    provider
        .start(Some(user.id), "/account".to_owned())
        .await
        .unwrap_or_else(|response| response)
}

pub async fn disconnect(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<ui::CsrfForm>,
) -> Response {
    let Some(provider) = &state.access.oidc else {
        return auth::not_found();
    };
    let caller = match ui::form_caller(&state, &headers, &form.csrf) {
        Ok(caller) => caller,
        Err(response) => return response,
    };
    let crate::access::Principal::User(user) = &caller.principal else {
        return refused();
    };
    match state.access.disconnect_identity(
        || auth::caller(&state, &headers).principal,
        &user.id,
        &provider.identity_source(),
    ) {
        Ok(()) => {
            let _ = state
                .access
                .audit(&caller.principal, "oidc.disconnect", "", true);
            Redirect::to("/account").into_response()
        }
        Err(error) => auth::access_error(error),
    }
}

#[derive(serde::Deserialize)]
pub struct Reply {
    #[serde(default)]
    state: String,
    /// Empty when the provider answers with an error, for example after the person declines.
    #[serde(default)]
    code: String,
}

const NOT_COMPLETED: &str = "Organization sign-in was not completed.";

// The browser arrives from the issuer without its Strict session cookie. A document on
// the app origin makes the next request same-site, including for a password-authenticated link.
pub async fn callback(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(reply): Query<Reply>,
) -> Response {
    let Some(provider) = &state.access.oidc else {
        return auth::not_found();
    };
    if reply.code.is_empty() {
        // Without a code nothing can be confirmed. End this browser's flow now and return
        // the person to the page they started from: their account when connecting.
        let connecting = auth::cookie(&headers, "rv_oidc").is_some_and(|binding| {
            provider.pending.lock().is_ok_and(|mut pending| {
                pending
                    .get(&binding)
                    .is_some_and(|flow| flow.state.secret() == &reply.state)
                    && pending
                        .remove(&binding)
                        .is_some_and(|flow| flow.person.is_some())
            })
        });
        let target = format!(
            "{}?m={}",
            if connecting { "/account" } else { "/" },
            ui::encode_value(NOT_COMPLETED)
        );
        return ui::moving_on_local("Organization sign-in", NOT_COMPLETED, &target);
    }
    let target = format!(
        "/oidc/finish?state={}&code={}",
        ui::encode_value(&reply.state),
        ui::encode_value(&reply.code)
    );
    ui::moving_on_local(
        "Continue to Cowork",
        "Completing organization sign-in.",
        &target,
    )
}

pub async fn finish(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(reply): Query<Reply>,
) -> Response {
    let Some(provider) = &state.access.oidc else {
        return auth::not_found();
    };
    provider
        .complete(&state, &headers, reply)
        .await
        .unwrap_or_else(|response| response)
}

#[cfg(test)]
mod tests;
