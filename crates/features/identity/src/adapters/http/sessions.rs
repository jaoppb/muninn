//! `POST /sessions`, `GET` and `DELETE /sessions/current`.

use axum::Json;
use axum::extract::Extension;
use axum::extract::rejection::JsonRejection;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{AppendHeaders, IntoResponse, Response};
use muninn_shared::http::{API_BASE, ClientAddress, ErrorBody, ErrorCode, Failure};

use super::answer::SessionAnswer;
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
    session: SessionAnswer,
    Extension(client): Extension<ClientAddress>,
    body: Result<Json<SignInBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let Json(body) = body.map_err(|_| Failure::from(ErrorCode::InvalidRequest))?;
    let key = ClientKey::new(client.network());
    let attempt = Attempt::new(body.email, Proposal::new(body.password), key);
    let signed_in = session.service().sign_in(attempt).await;
    let signed_in = signed_in.map_err(|error| refused(&error, client))?;
    let headers = AppendHeaders([
        (header::LOCATION, format!("{API_BASE}/sessions/current")),
        (header::SET_COOKIE, cookie::holding(signed_in.token())),
    ]);
    let session = session.answer(signed_in.user(), signed_in.csrf()).await?;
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
    session: SessionAnswer,
    Extension(live): Extension<Live>,
) -> Result<Json<SessionResource>, Failure> {
    let session = session.answer(live.user(), live.session().csrf()).await?;
    Ok(Json(session))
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
    session: SessionAnswer,
    Extension(live): Extension<Live>,
    headers: HeaderMap,
) -> Response {
    let Some(token) = cookie::token(&headers) else {
        return dropping_cookie(ErrorCode::Unauthenticated);
    };
    let ended = session.answer(live.user(), live.session().csrf()).await;
    let ended = match ended {
        Ok(ended) => ended,
        Err(failure) => return failure.into_response(),
    };
    match session.service().sign_out(&token).await {
        Ok(_) => dropping_cookie(Json(ended)),
        Err(error @ IdentityError::Unauthenticated) => dropping_cookie(refusal(&error)),
        Err(error) => refusal(&error).into_response(),
    }
}
