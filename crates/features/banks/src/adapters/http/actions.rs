//! `POST /banks/{id}/{rename,change-icon,change-color}`.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::response::IntoResponse;
use muninn_shared::http::{ErrorBody, Failure, color, icon};

use super::BankService;
use super::extract::Target;
use super::refusal::refused;
use super::resources::{BankResource, answer};
use super::wire::{ChangeBankColorBody, ChangeBankIconBody, RenameBankBody, name, read};
use crate::application::Edit;

/// Rename a bank, everywhere it is used.
#[utoipa::path(
    post,
    path = "/banks/{id}/rename",
    operation_id = "rename_bank",
    params(
        ("id" = String, Path, description = "The bank"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = RenameBankBody,
    responses(
        (status = 200, description = "The bank as it is now", body = BankResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`version_conflict` or `name_taken`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`invalid_name`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn rename(
    State(service): State<Arc<BankService>>,
    target: Target,
    body: Result<Json<RenameBankBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let seen = target.seen(body.version)?;
    let edit = Edit::new(target.request(), seen.version());
    let found = service.rename(edit, name(&body.name)?).await;
    let found = found.map_err(|error| refused(&error, seen))?;
    Ok(answer(&found))
}

/// Pick another icon for a bank, or none.
#[utoipa::path(
    post,
    path = "/banks/{id}/change-icon",
    operation_id = "change_bank_icon",
    params(
        ("id" = String, Path, description = "The bank"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = ChangeBankIconBody,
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
        (status = 422, description = "`unknown_icon`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn change_icon(
    State(service): State<Arc<BankService>>,
    target: Target,
    body: Result<Json<ChangeBankIconBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let seen = target.seen(body.version)?;
    let edit = Edit::new(target.request(), seen.version());
    let found = service.change_icon(edit, icon(body.icon.as_deref())?).await;
    let found = found.map_err(|error| refused(&error, seen))?;
    Ok(answer(&found))
}

/// Pick another color for a bank, or none.
#[utoipa::path(
    post,
    path = "/banks/{id}/change-color",
    operation_id = "change_bank_color",
    params(
        ("id" = String, Path, description = "The bank"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = ChangeBankColorBody,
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
        (status = 422, description = "`unknown_color`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn change_color(
    State(service): State<Arc<BankService>>,
    target: Target,
    body: Result<Json<ChangeBankColorBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let seen = target.seen(body.version)?;
    let edit = Edit::new(target.request(), seen.version());
    let found = service
        .change_color(edit, color(body.color.as_deref())?)
        .await;
    let found = found.map_err(|error| refused(&error, seen))?;
    Ok(answer(&found))
}
