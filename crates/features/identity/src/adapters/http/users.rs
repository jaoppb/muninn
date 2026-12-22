//! `POST /users`.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Extension, State};
use axum::http::{StatusCode, header};
use axum::response::{AppendHeaders, IntoResponse};
use muninn_core::Uuid;
use muninn_core::ids::{CorrelationId, UserId};
use muninn_shared::http::{API_BASE, ErrorBody, ErrorCode, Failure};

use super::Service;
use super::refusal::refusal;
use super::wire::{RegisterBody, UserResource};
use crate::application::{Credentials, Origin, Registration};
use crate::domain::{Email, Proposal, SetupToken};

/// The client's id, which must be a UUID v7.
fn user_id(text: &str) -> Result<UserId, Failure> {
    let parsed = Uuid::parse_str(text).ok();
    let accepted = parsed.filter(|uuid| uuid.get_version_num() == 7);
    accepted
        .map(UserId::from)
        .ok_or_else(|| ErrorCode::InvalidRequest.naming("id"))
}

fn registration(body: RegisterBody, correlation: CorrelationId) -> Result<Registration, Failure> {
    let parsed = user_id(&body.account.user_id)?;
    let email =
        Email::parse(&body.account.email).map_err(|_| ErrorCode::InvalidEmail.naming("email"))?;
    let credentials = Credentials::new(email, Proposal::new(body.account.password));
    let origin = Origin::new(parsed, correlation);
    let request = Registration::new(origin, credentials, body.locale.into());
    Ok(request.with_token(body.setup_token.map(SetupToken::new)))
}

/// Register a user. It does not sign them in.
#[utoipa::path(
    post,
    path = "/users",
    request_body = RegisterBody,
    responses(
        (status = 201, description = "The user exists", body = UserResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 403, description = "`registration_closed`, `invalid_setup_token` or `origin_refused`", body = ErrorBody),
        (status = 409, description = "`email_taken` or `already_exists`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`invalid_email` or a `password_*` rule", body = ErrorBody),
        (status = 429, description = "`too_many_requests`, with `Retry-After`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn register(
    State(service): State<Arc<Service>>,
    Extension(correlation): Extension<CorrelationId>,
    body: Result<Json<RegisterBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let Json(body) = body.map_err(|_| Failure::from(ErrorCode::InvalidRequest))?;
    let request = registration(body, correlation)?;
    let user = service.register(request).await;
    let user = user.map_err(|error| refusal(&error))?;
    let headers = AppendHeaders([
        (
            header::LOCATION,
            format!("{API_BASE}/users/{}", user.user_id()),
        ),
        (header::ETAG, format!("\"{}\"", user.version().get())),
    ]);
    Ok((
        StatusCode::CREATED,
        headers,
        Json(UserResource::from(&user)),
    ))
}
