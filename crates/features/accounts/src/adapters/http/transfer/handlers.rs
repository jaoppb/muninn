//! `POST /transfers` and `GET /transfers/{id}`.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use axum::http::{StatusCode, header};
use axum::response::{AppendHeaders, IntoResponse};
use muninn_shared::http::{API_BASE, Actor, ErrorBody, ErrorCode, Failure};

use super::TransferService;
use super::answers::{TransferResource, answer};
use super::extract::{Caller, key};
use super::refusal::refusal;
use super::wire::{RegisterTransferBody, id_in};

/// The body, unless it cannot be read.
pub(super) fn read<T>(body: Result<Json<T>, JsonRejection>) -> Result<T, Failure> {
    let body = body.map_err(|_| Failure::from(ErrorCode::InvalidRequest));
    body.map(|Json(body)| body)
}

/// Move money between two of the person's accounts.
#[utoipa::path(
    post,
    path = "/transfers",
    operation_id = "register_transfer",
    request_body = RegisterTransferBody,
    responses(
        (status = 201, description = "The new transfer", body = TransferResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 409, description = "`already_exists`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`same_account`, `invalid_amount`, `unknown_currency`, `currency_mismatch`, `invalid_note`, `too_many_tags`, `unknown_account`, `account_archived`, `unknown_tag` or `tag_archived`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn register(
    State(service): State<Arc<TransferService>>,
    caller: Caller,
    body: Result<Json<RegisterTransferBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let transfer_id =
        id_in(&body.transfer_id).ok_or_else(|| ErrorCode::InvalidRequest.naming("id"))?;
    let request = caller.about(transfer_id);
    let found = service.register(request, body.details()?).await;
    let found = found.map_err(|error| refusal(&error))?;
    let location = format!("{API_BASE}/transfers/{transfer_id}");
    let headers = AppendHeaders([(header::LOCATION, location)]);
    Ok((StatusCode::CREATED, headers, answer(&found)))
}

/// One transfer, voided or not.
#[utoipa::path(
    get,
    path = "/transfers/{id}",
    operation_id = "get_transfer",
    params(("id" = String, Path, description = "The transfer")),
    responses(
        (status = 200, description = "The transfer", body = TransferResource),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn get(
    State(service): State<Arc<TransferService>>,
    actor: Actor,
    path: Result<Path<String>, PathRejection>,
) -> Result<impl IntoResponse, Failure> {
    let found = service.get(key(actor, path)?).await;
    let found = found.map_err(|error| refusal(&error))?;
    Ok(answer(&found))
}
