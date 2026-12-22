//! `POST /sessions`, `GET /sessions/current` and `POST /sessions/current/sign-out`.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{AppendHeaders, IntoResponse, Response};
use muninn_shared::http::{ErrorBody, ErrorCode, Failure};

use super::Service;
use super::cookie;
use super::refusal::refusal;
use super::wire::{SessionResource, SignInBody};
use crate::application::IdentityError;

/// Sign in.
#[utoipa::path(
    post,
    path = "/sessions",
    request_body = SignInBody,
    responses(
        (status = 201, description = "A new session, carried by the cookie", body = SessionResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`invalid_credentials`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn sign_in(
    State(service): State<Arc<Service>>,
    body: Result<Json<SignInBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let Json(body) = body.map_err(|_| Failure::from(ErrorCode::InvalidRequest))?;
    let signed_in = service.sign_in(&body.email, body.password).await;
    let signed_in = signed_in.map_err(|error| refusal(&error))?;
    let headers = AppendHeaders([
        (header::LOCATION, "/api/v1/sessions/current".to_owned()),
        (header::SET_COOKIE, cookie::holding(signed_in.token())),
    ]);
    let session = SessionResource::from(signed_in.user());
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
    headers: HeaderMap,
) -> Result<Json<SessionResource>, Failure> {
    let token = cookie::token(&headers);
    let token = token.ok_or_else(|| Failure::from(ErrorCode::Unauthenticated))?;
    let user = service.current(&token).await;
    let user = user.map_err(|error| refusal(&error))?;
    Ok(Json(SessionResource::from(&user)))
}

/// An answer that also makes the browser drop its cookie.
fn dropping_cookie(answer: impl IntoResponse) -> Response {
    let cleared = AppendHeaders([(header::SET_COOKIE, cookie::cleared())]);
    (cleared, answer).into_response()
}

/// Sign out: the session is deleted on the server and the cookie cleared.
#[utoipa::path(
    post,
    path = "/sessions/current/sign-out",
    responses(
        (status = 200, description = "The session that ended", body = SessionResource),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn sign_out(State(service): State<Arc<Service>>, headers: HeaderMap) -> Response {
    let Some(token) = cookie::token(&headers) else {
        return dropping_cookie(ErrorCode::Unauthenticated);
    };
    match service.sign_out(&token).await {
        Ok(user) => dropping_cookie(Json(SessionResource::from(&user))),
        Err(error @ IdentityError::Unauthenticated) => dropping_cookie(refusal(&error)),
        Err(error) => refusal(&error).into_response(),
    }
}
