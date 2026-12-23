//! `POST /transfers/{id}/{amend,void}`.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::response::IntoResponse;
use muninn_shared::http::{ErrorBody, Failure};

use super::TransferService;
use super::answers::{TransferResource, answer};
use super::extract::Target;
use super::handlers::read;
use super::refusal::refused;
use super::wire::{AmendTransferBody, TransferVersionBody};

/// Replace the values of a transfer. The same values again record nothing.
#[utoipa::path(
    post,
    path = "/transfers/{id}/amend",
    operation_id = "amend_transfer",
    params(
        ("id" = String, Path, description = "The transfer"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = AmendTransferBody,
    responses(
        (status = 200, description = "The transfer as it is now", body = TransferResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`version_conflict` or `transfer_voided`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`same_account`, `invalid_amount`, `unknown_currency`, `currency_mismatch`, `invalid_note`, `too_many_tags`, `unknown_account`, `account_archived`, `unknown_tag` or `tag_archived`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn amend(
    State(service): State<Arc<TransferService>>,
    target: Target,
    body: Result<Json<AmendTransferBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let seen = target.seen(body.version)?;
    let found = service.amend(seen.edit(), body.details()?).await;
    let found = found.map_err(|error| refused(&error, seen.precondition()))?;
    Ok(answer(&found))
}

/// Void a transfer: both balances are restored and it takes no change. There is no way back.
#[utoipa::path(
    post,
    path = "/transfers/{id}/void",
    operation_id = "void_transfer",
    params(
        ("id" = String, Path, description = "The transfer"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = TransferVersionBody,
    responses(
        (status = 200, description = "The voided transfer", body = TransferResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`version_conflict` or `transfer_voided`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn void(
    State(service): State<Arc<TransferService>>,
    target: Target,
    body: Result<Json<TransferVersionBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let seen = target.seen(read(body)?.version)?;
    let found = service.void(seen.edit()).await;
    let found = found.map_err(|error| refused(&error, seen.precondition()))?;
    Ok(answer(&found))
}
