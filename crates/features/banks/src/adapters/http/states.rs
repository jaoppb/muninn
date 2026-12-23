//! `POST /banks/{id}/{archive,unarchive}`.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::response::IntoResponse;
use muninn_shared::http::{ErrorBody, Failure};

use super::BankService;
use super::extract::Target;
use super::refusal::refused;
use super::resources::{BankResource, answer};
use super::wire::{BankVersionBody, read};
use crate::application::Edit;

/// Stop offering a bank for new accounts and cards.
#[utoipa::path(
    post,
    path = "/banks/{id}/archive",
    operation_id = "archive_bank",
    params(
        ("id" = String, Path, description = "The bank"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = BankVersionBody,
    responses(
        (status = 200, description = "The bank as it is now", body = BankResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`version_conflict`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`bank_already_archived`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn archive(
    State(service): State<Arc<BankService>>,
    target: Target,
    body: Result<Json<BankVersionBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let seen = target.seen(body.version)?;
    let edit = Edit::new(target.request(), seen.version());
    let found = service.archive(edit).await;
    let found = found.map_err(|error| refused(&error, seen))?;
    Ok(answer(&found))
}

/// Offer an archived bank again.
#[utoipa::path(
    post,
    path = "/banks/{id}/unarchive",
    operation_id = "unarchive_bank",
    params(
        ("id" = String, Path, description = "The bank"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = BankVersionBody,
    responses(
        (status = 200, description = "The bank as it is now", body = BankResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`version_conflict`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`bank_not_archived`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn unarchive(
    State(service): State<Arc<BankService>>,
    target: Target,
    body: Result<Json<BankVersionBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let seen = target.seen(body.version)?;
    let edit = Edit::new(target.request(), seen.version());
    let found = service.unarchive(edit).await;
    let found = found.map_err(|error| refused(&error, seen))?;
    Ok(answer(&found))
}
