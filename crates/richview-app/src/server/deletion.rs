//! Session-scoped hosted deletion preflight and confirmation.
use super::{AppState, auth};
use crate::access::{AccessError, Principal};
use axum::{
    Form, Json,
    extract::{
        Path, Query, State,
        rejection::{JsonRejection, QueryRejection},
    },
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use serde_json::json;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct AccountRequest {
    pub(super) scope: String,
    pub(super) confirm: bool,
    #[serde(default)]
    pub(super) successors: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PasswordProof {
    pub(super) password: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct EmailProof {
    csrf: String,
    token: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct EmptyQuery {}

pub(super) async fn verify_email(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<EmailProof>,
) -> Response {
    let caller = match super::ui::form_caller(&state, &headers, &form.csrf) {
        Ok(caller) => caller,
        Err(response) => return response,
    };
    let Some(session) = caller.session else {
        return auth::unauthorized();
    };
    let _privacy = state.access.mail_privacy.lock().await;
    let result = state.access.confirm_deletion_email(&session, &form.token);
    let _ = state.access.audit(
        &caller.principal,
        "account.deletion-verification-email",
        "",
        result.is_ok(),
    );
    match result {
        Ok(()) => (StatusCode::SEE_OTHER, [(header::LOCATION, "/account")]).into_response(),
        Err(AccessError::Storage(_)) => super::api_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "Verification is unavailable; start again",
        ),
        Err(error) => auth::access_error(error),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct DataRequest {
    pub(super) scope: String,
    pub(super) confirm: bool,
}

pub(super) async fn data_preflight(
    State(state): State<AppState>,
    headers: HeaderMap,
    query: Result<Query<EmptyQuery>, QueryRejection>,
) -> Response {
    let caller = auth::caller(&state, &headers);
    let (Some(_), Principal::User(user)) = (caller.session, caller.principal) else {
        return auth::unauthorized();
    };
    if query.is_err() {
        return super::api_error(StatusCode::BAD_REQUEST, "Invalid deletion request");
    }
    match state.access.data_deletion_preflight(&user.id) {
        Ok(plan) => Json(plan).into_response(),
        Err(error) => auth::access_error(error),
    }
}

pub(super) async fn delete_data(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<DataRequest>, JsonRejection>,
) -> Response {
    let caller = match auth::mutating(&state, &headers) {
        Ok(caller) => caller,
        Err(response) => return response,
    };
    let (Some(session), Principal::User(user)) = (caller.session, &caller.principal) else {
        return auth::unauthorized();
    };
    let Ok(Json(body)) = body else {
        return super::api_error(StatusCode::BAD_REQUEST, "Invalid deletion request");
    };
    if !body.confirm {
        return super::api_error(StatusCode::BAD_REQUEST, "Confirmation required");
    }
    let publication = state.access.publication.clone().lock_owned().await;
    let privacy = state.access.mail_privacy.clone().lock_owned().await;
    let Some(queue) = state.access.mail_queue() else {
        return super::api_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "Mail is unavailable; no deletion started",
        );
    };
    if !matches!(
        tokio::time::timeout(std::time::Duration::from_secs(30), queue.flush()).await,
        Ok(Ok(()))
    ) {
        return super::api_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "Mail is busy; no deletion started",
        );
    }
    if state
        .access
        .audit(&caller.principal, "data.delete-attempt", &user.id, true)
        .is_err()
    {
        return super::api_error(StatusCode::SERVICE_UNAVAILABLE, "Audit unavailable");
    }
    let access = state.access.clone();
    let storage = state.storage.clone();
    let result = tokio::task::spawn_blocking(move || {
        let (_publication, _privacy) = (publication, privacy);
        access.delete_personal_data(&session, &body.scope, &storage)
    })
    .await;
    match result {
        Ok(Ok(count)) => Json(json!({"deleted":true,"reports":count})).into_response(),
        Ok(Err(AccessError::Credentials)) => super::api_error(
            StatusCode::UNAUTHORIZED,
            "Verify your identity again before deleting data",
        ),
        Ok(Err(AccessError::Invalid(message))) => super::api_error(StatusCode::CONFLICT, message),
        Ok(Err(AccessError::Storage(_)))
            if state
                .access
                .pending_data_deletion_jobs()
                .iter()
                .any(|job| job.person == user.id) =>
        {
            (
                StatusCode::ACCEPTED,
                Json(json!({"deleted":false,"status":"pending"})),
            )
                .into_response()
        }
        Ok(Err(AccessError::Storage(_))) => super::api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Data deletion may have started; check its status",
        ),
        Ok(Err(error)) => auth::access_error(error),
        Err(_) => super::api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Data deletion may have started; check its status",
        ),
    }
}

pub(super) async fn verify_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<PasswordProof>, JsonRejection>,
) -> Response {
    let caller = match auth::mutating(&state, &headers) {
        Ok(caller) => caller,
        Err(response) => return response,
    };
    let (Some(session), Principal::User(user)) = (caller.session, &caller.principal) else {
        return auth::unauthorized();
    };
    let Ok(Json(body)) = body else {
        return super::api_error(StatusCode::BAD_REQUEST, "Invalid verification request");
    };
    let result =
        match auth::sign_in_bounded(state.access.clone(), &user.email, &body.password).await {
            Ok((proof, _)) => state
                .access
                .confirm_deletion_password(&session, &proof, &user.id),
            Err(error) => Err(error),
        };
    let _ = state.access.audit(
        &caller.principal,
        "account.deletion-verification",
        &user.id,
        result.is_ok(),
    );
    match result {
        Ok(()) => Json(json!({"verified":true,"validForSeconds":600})).into_response(),
        Err(AccessError::Storage(_)) => super::api_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "Verification is unavailable; try again",
        ),
        Err(error) => auth::access_error(error),
    }
}

pub(super) async fn preflight(
    State(state): State<AppState>,
    headers: HeaderMap,
    query: Result<Query<EmptyQuery>, QueryRejection>,
) -> Response {
    let caller = auth::caller(&state, &headers);
    let (Some(_), Principal::User(user)) = (caller.session, caller.principal) else {
        return auth::unauthorized();
    };
    if query.is_err() {
        return super::api_error(StatusCode::BAD_REQUEST, "Invalid deletion request");
    }
    match state.access.deletion_preflight(&user.id) {
        Ok(plan) => Json(plan).into_response(),
        Err(error) => auth::access_error(error),
    }
}

pub(super) async fn job_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    query: Result<Query<EmptyQuery>, QueryRejection>,
) -> Response {
    let Some(token) = auth::bearer(&headers) else {
        return auth::unauthorized();
    };
    if query.is_err() {
        return super::api_error(StatusCode::BAD_REQUEST, "Invalid deletion request");
    }
    let pending = state.access.deletion_job_status(token);
    let audited = state.access.audit(
        &Principal::Anonymous,
        "account.deletion-status",
        &crate::access::digest(token),
        pending.is_some(),
    );
    let Some(pending) = pending else {
        return auth::not_found();
    };
    if audited.is_err() {
        return super::api_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "Status is unavailable; try again",
        );
    }
    let mut response = Json(json!({"status":"pending", "pending":pending})).into_response();
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, "no-store".parse().unwrap());
    response
}

pub(super) async fn named_job_status(
    State(state): State<AppState>,
    Path(job): Path<String>,
    headers: HeaderMap,
    query: Result<Query<EmptyQuery>, QueryRejection>,
) -> Response {
    let Some(token) = auth::bearer(&headers) else {
        return auth::unauthorized();
    };
    if crate::access::digest(token) != job {
        let _ = state.access.audit(
            &Principal::Anonymous,
            "account.deletion-status",
            &crate::access::digest(token),
            false,
        );
        return auth::unauthorized();
    }
    job_status(State(state), headers, query).await
}

pub(super) async fn delete_account(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Result<Json<AccountRequest>, JsonRejection>,
) -> Response {
    let caller = match auth::mutating(&state, &headers) {
        Ok(caller) => caller,
        Err(response) => return response,
    };
    let (Some(session), Principal::User(user)) = (caller.session, &caller.principal) else {
        return auth::unauthorized();
    };
    let Ok(Json(body)) = body else {
        return super::api_error(StatusCode::BAD_REQUEST, "Invalid deletion request");
    };
    if !body.confirm {
        return super::api_error(StatusCode::BAD_REQUEST, "Confirmation required");
    }
    let _publication = state.access.publication.lock().await;
    let _privacy = state.access.mail_privacy.lock().await;
    let Some(queue) = state.access.mail_queue() else {
        return super::api_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "Mail is unavailable; no deletion started",
        );
    };
    if !matches!(
        tokio::time::timeout(std::time::Duration::from_secs(30), queue.flush()).await,
        Ok(Ok(()))
    ) {
        return super::api_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "Mail is busy; no deletion started",
        );
    }
    if state
        .access
        .audit(&caller.principal, "account.delete-attempt", &user.id, true)
        .is_err()
    {
        return super::api_error(StatusCode::SERVICE_UNAVAILABLE, "Audit unavailable");
    }
    match state
        .access
        .begin_deletion_job(&session, &body.scope, &body.successors)
    {
        Ok(token) => {
            #[cfg(test)]
            crate::test_points::reach("deletion.issue-audit", &user.id);
            let _ = state
                .access
                .record_deletion_issuance(&crate::access::digest(&token));
            let mut response = (
                StatusCode::ACCEPTED,
                Json(
                    json!({"statusId":crate::access::digest(&token),"statusToken":token,"status":"pending","statusExpiresInSeconds":86400}),
                ),
            )
                .into_response();
            response
                .headers_mut()
                .insert(header::CACHE_CONTROL, "no-store".parse().unwrap());
            response.headers_mut().insert(
                header::SET_COOKIE,
                auth::session_cookie(&state, "", 0).parse().unwrap(),
            );
            auth::clear_browser_storage(&mut response);
            response
        }
        Err(AccessError::Credentials) => super::api_error(
            StatusCode::UNAUTHORIZED,
            "Sign in again before deleting your account",
        ),
        Err(AccessError::Invalid(_)) => super::api_error(
            StatusCode::CONFLICT,
            "Deletion could not start. Review the preflight and organization successors.",
        ),
        Err(AccessError::Storage(_)) => super::api_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Deletion may have started. Contact daniel@richview.ai before retrying.",
        ),
        Err(error) => auth::access_error(error),
    }
}
