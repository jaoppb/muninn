//! `POST /accounts/{id}/{rename,correct-opening,change-icon,change-color,archive}`.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::response::IntoResponse;
use muninn_shared::http::{ErrorBody, ErrorCode, Failure, color, icon};

use super::AccountService;
use super::extract::Target;
use super::refusal::refused;
use super::wire::{
    AccountResource, AccountVersionBody, ChangeAccountColorBody, ChangeAccountIconBody,
    CorrectOpeningBody, RenameAccountBody, answer, name,
};
use crate::application::Edit;

fn read<T>(body: Result<Json<T>, JsonRejection>) -> Result<T, Failure> {
    let body = body.map_err(|_| Failure::from(ErrorCode::InvalidRequest));
    body.map(|Json(body)| body)
}

/// Rename an account.
#[utoipa::path(
    post,
    path = "/accounts/{id}/rename",
    operation_id = "rename_account",
    params(
        ("id" = String, Path, description = "The account"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = RenameAccountBody,
    responses(
        (status = 200, description = "The account as it is now", body = AccountResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`version_conflict`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`invalid_name` or `account_archived`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn rename(
    State(service): State<Arc<AccountService>>,
    target: Target,
    body: Result<Json<RenameAccountBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let seen = target.seen(body.version)?;
    let edit = Edit::new(target.request(), seen.version());
    let found = service.rename(edit, name(&body.name)?).await;
    Ok(answer(&found.map_err(|error| refused(&error, seen))?))
}

/// Replace a mistyped opening balance or date.
#[utoipa::path(
    post,
    path = "/accounts/{id}/correct-opening",
    operation_id = "correct_account_opening",
    params(
        ("id" = String, Path, description = "The account"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = CorrectOpeningBody,
    responses(
        (status = 200, description = "The account as it is now", body = AccountResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`version_conflict`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`account_archived`, `unknown_currency` or `currency_mismatch`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn correct_opening(
    State(service): State<Arc<AccountService>>,
    target: Target,
    body: Result<Json<CorrectOpeningBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let seen = target.seen(body.version)?;
    let edit = Edit::new(target.request(), seen.version());
    let found = service.correct_opening(edit, body.opening()?).await;
    Ok(answer(&found.map_err(|error| refused(&error, seen))?))
}

/// Give an account another icon, or none.
#[utoipa::path(
    post,
    path = "/accounts/{id}/change-icon",
    operation_id = "change_account_icon",
    params(
        ("id" = String, Path, description = "The account"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = ChangeAccountIconBody,
    responses(
        (status = 200, description = "The account as it is now", body = AccountResource),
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
    State(service): State<Arc<AccountService>>,
    target: Target,
    body: Result<Json<ChangeAccountIconBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let seen = target.seen(body.version)?;
    let edit = Edit::new(target.request(), seen.version());
    let found = service.change_icon(edit, icon(body.icon.as_deref())?).await;
    Ok(answer(&found.map_err(|error| refused(&error, seen))?))
}

/// Give an account another color, or none.
#[utoipa::path(
    post,
    path = "/accounts/{id}/change-color",
    operation_id = "change_account_color",
    params(
        ("id" = String, Path, description = "The account"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = ChangeAccountColorBody,
    responses(
        (status = 200, description = "The account as it is now", body = AccountResource),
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
    State(service): State<Arc<AccountService>>,
    target: Target,
    body: Result<Json<ChangeAccountColorBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let seen = target.seen(body.version)?;
    let edit = Edit::new(target.request(), seen.version());
    let found = service
        .change_color(edit, color(body.color.as_deref())?)
        .await;
    Ok(answer(&found.map_err(|error| refused(&error, seen))?))
}

/// Close an account to new entries, for good.
#[utoipa::path(
    post,
    path = "/accounts/{id}/archive",
    operation_id = "archive_account",
    params(
        ("id" = String, Path, description = "The account"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = AccountVersionBody,
    responses(
        (status = 200, description = "The account as it is now", body = AccountResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`version_conflict`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`account_archived`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn archive(
    State(service): State<Arc<AccountService>>,
    target: Target,
    body: Result<Json<AccountVersionBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let seen = target.seen(body.version)?;
    let edit = Edit::new(target.request(), seen.version());
    let found = service.archive(edit).await;
    Ok(answer(&found.map_err(|error| refused(&error, seen))?))
}
