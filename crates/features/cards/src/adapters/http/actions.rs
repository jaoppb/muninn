//! `POST /cards/{id}/{edit,change-icon,archive}`.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::response::IntoResponse;
use muninn_shared::http::{ErrorBody, ErrorCode, Failure, color, icon};

use super::CardService;
use super::extract::Target;
use super::refusal::refused;
use super::resources::{CardResource, answer};
use super::shown::shown;
use super::wire::{CardVersionBody, ChangeCardColorBody, ChangeCardIconBody, EditCardBody};
use crate::application::Edit;

fn read<T>(body: Result<Json<T>, JsonRejection>) -> Result<T, Failure> {
    let body = body.map_err(|_| Failure::from(ErrorCode::InvalidRequest));
    body.map(|Json(body)| body)
}

/// Replace every editable value of a card.
#[utoipa::path(
    post,
    path = "/cards/{id}/edit",
    operation_id = "edit_card",
    params(
        ("id" = String, Path, description = "The card"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = EditCardBody,
    responses(
        (status = 200, description = "The card as it is now", body = CardResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`version_conflict`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`invalid_name`, `invalid_amount`, `invalid_day`, `unknown_currency`, `currency_mismatch`, `card_archived`, `unknown_bank`, `archived_bank`, `unknown_card_product` or `invalid_last_four`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn edit(
    State(service): State<Arc<CardService>>,
    target: Target,
    body: Result<Json<EditCardBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let seen = target.seen(body.version)?;
    let edit = Edit::new(target.request(), seen.version());
    let found = service.edit(edit, body.details()?).await;
    let found = found.map_err(|error| refused(&error, seen))?;
    Ok(answer(&shown(&service, target.request(), found).await?))
}

/// Give a card another icon, or none.
#[utoipa::path(
    post,
    path = "/cards/{id}/change-icon",
    operation_id = "change_card_icon",
    params(
        ("id" = String, Path, description = "The card"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = ChangeCardIconBody,
    responses(
        (status = 200, description = "The card as it is now", body = CardResource),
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
    State(service): State<Arc<CardService>>,
    target: Target,
    body: Result<Json<ChangeCardIconBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let seen = target.seen(body.version)?;
    let edit = Edit::new(target.request(), seen.version());
    let found = service.change_icon(edit, icon(body.icon.as_deref())?).await;
    let found = found.map_err(|error| refused(&error, seen))?;
    Ok(answer(&shown(&service, target.request(), found).await?))
}

/// Give a card another color, or none.
#[utoipa::path(
    post,
    path = "/cards/{id}/change-color",
    operation_id = "change_card_color",
    params(
        ("id" = String, Path, description = "The card"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = ChangeCardColorBody,
    responses(
        (status = 200, description = "The card as it is now", body = CardResource),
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
    State(service): State<Arc<CardService>>,
    target: Target,
    body: Result<Json<ChangeCardColorBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let seen = target.seen(body.version)?;
    let edit = Edit::new(target.request(), seen.version());
    let found = service
        .change_color(edit, color(body.color.as_deref())?)
        .await;
    let found = found.map_err(|error| refused(&error, seen))?;
    Ok(answer(&shown(&service, target.request(), found).await?))
}

/// Close a card to changes, for good.
#[utoipa::path(
    post,
    path = "/cards/{id}/archive",
    operation_id = "archive_card",
    params(
        ("id" = String, Path, description = "The card"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = CardVersionBody,
    responses(
        (status = 200, description = "The card as it is now", body = CardResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`version_conflict`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`card_archived`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn archive(
    State(service): State<Arc<CardService>>,
    target: Target,
    body: Result<Json<CardVersionBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let seen = target.seen(body.version)?;
    let edit = Edit::new(target.request(), seen.version());
    let found = service.archive(edit).await;
    let found = found.map_err(|error| refused(&error, seen))?;
    Ok(answer(&shown(&service, target.request(), found).await?))
}
