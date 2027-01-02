//! `POST /sessions`, `GET` and `DELETE /sessions/current`.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Extension, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{AppendHeaders, IntoResponse, Response};
use muninn_shared::http::{API_BASE, ClientAddress, ErrorBody, ErrorCode, Failure};

use super::Service;
use super::cookie;
use super::refusal::{refusal, refused};
use super::wire::{SessionResource, SignInBody};
use crate::application::{Attempt, IdentityError, Live};
use crate::domain::{ClientKey, Proposal};

/// Sign in.
#[utoipa::path(
    post,
    path = "/sessions",
    request_body = SignInBody,
    responses(
        (status = 201, description = "A new session, carried by the cookie", body = SessionResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`invalid_credentials`", body = ErrorBody),
        (status = 403, description = "`origin_refused`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 429, description = "`too_many_requests`, with `Retry-After`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn sign_in(
    State(service): State<Arc<Service>>,
    Extension(client): Extension<ClientAddress>,
    body: Result<Json<SignInBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let Json(body) = body.map_err(|_| Failure::from(ErrorCode::InvalidRequest))?;
    let key = ClientKey::new(client.network());
    let attempt = Attempt::new(body.email, Proposal::new(body.password), key);
    let signed_in = service.sign_in(attempt).await;
    let signed_in = signed_in.map_err(|error| refused(&error, client))?;
    let headers = AppendHeaders([
        (header::LOCATION, format!("{API_BASE}/sessions/current")),
        (header::SET_COOKIE, cookie::holding(signed_in.token())),
    ]);
    let csrf = service.masked(signed_in.csrf());
    let csrf = csrf.map_err(|error| refusal(&error))?;
    let session = SessionResource::new(signed_in.user(), csrf);
    Ok((StatusCode::CREATED, headers, Json(session)))
}

/// Who is signed in.
#[utoipa::path(
    get,
    path = "/sessions/current",
    responses(
        (status = 200, description = "The live session", body = SessionResource),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn current(
    State(service): State<Arc<Service>>,
    Extension(live): Extension<Live>,
) -> Result<Json<SessionResource>, Failure> {
    let csrf = service.masked(live.session().csrf());
    let csrf = csrf.map_err(|error| refusal(&error))?;
    Ok(Json(SessionResource::new(live.user(), csrf)))
}

/// An answer that also makes the browser drop its cookie.
fn dropping_cookie(answer: impl IntoResponse) -> Response {
    let cleared = AppendHeaders([(header::SET_COOKIE, cookie::cleared())]);
    (cleared, answer).into_response()
}

/// Sign out: the session is deleted on the server and the cookie cleared.
#[utoipa::path(
    delete,
    path = "/sessions/current",
    responses(
        (status = 200, description = "The session that ended", body = SessionResource),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn sign_out(
    State(service): State<Arc<Service>>,
    Extension(live): Extension<Live>,
    headers: HeaderMap,
) -> Response {
    let Some(token) = cookie::token(&headers) else {
        return dropping_cookie(ErrorCode::Unauthenticated);
    };
    let csrf = match service.masked(live.session().csrf()) {
        Ok(csrf) => csrf,
        Err(error) => return refusal(&error).into_response(),
    };
    match service.sign_out(&token).await {
        Ok(user) => dropping_cookie(Json(SessionResource::new(&user, csrf))),
        Err(error @ IdentityError::Unauthenticated) => dropping_cookie(refusal(&error)),
        Err(error) => refusal(&error).into_response(),
    }
}
