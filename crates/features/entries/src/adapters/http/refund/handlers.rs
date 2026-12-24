//! The four routes on refunds.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use axum::http::{StatusCode, header};
use axum::response::{AppendHeaders, IntoResponse};
use muninn_shared::http::{API_BASE, Actor, ErrorBody, ErrorCode, Failure, etag};

use super::super::RefundService;
use super::super::extract::Caller;
use super::refusal::{refusal, refused};
use super::target::{Target, key, request};
use super::wire::{AmendRefundBody, RefundResource, RefundVersionBody, RegisterRefundBody};
use crate::application::RefundProfile;

fn read<T>(body: Result<Json<T>, JsonRejection>) -> Result<T, Failure> {
    let body = body.map_err(|_| Failure::from(ErrorCode::InvalidRequest));
    body.map(|Json(body)| body)
}

/// A refund as the answer to a request for it, with its `ETag`.
async fn answer(
    service: &RefundService,
    found: &RefundProfile,
) -> Result<impl IntoResponse + use<>, Failure> {
    let closing = service.statement_closing(found).await;
    let closing = closing.map_err(|error| refusal(&error))?;
    let headers = AppendHeaders([(header::ETAG, etag(found.version()))]);
    Ok((headers, Json(RefundResource::new(found, closing))))
}

/// Refund a card purchase, wholly or in part. It lands on the statement open on its date, or on
/// the one open today when that has closed, and frees the card's limit at once.
#[utoipa::path(
    post,
    path = "/refunds",
    operation_id = "register_refund",
    request_body = RegisterRefundBody,
    responses(
        (status = 201, description = "The new refund", body = RefundResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 409, description = "`already_exists` or `version_conflict`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`invalid_amount`, `unknown_currency`, `currency_mismatch`, `invalid_note`, `unknown_expense`, `expense_voided`, `not_a_card_purchase`, `refund_before_purchase` or `refund_exceeds_purchase`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn register(
    State(service): State<Arc<RefundService>>,
    caller: Caller,
    body: Result<Json<RegisterRefundBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let asked_for = read(body)?.asked()?;
    let refund_id = asked_for.refund_id();
    let asked = request(&caller, refund_id);
    let found = service.register(asked, asked_for.draft()).await;
    let found = found.map_err(|error| refusal(&error))?;
    let location = format!("{API_BASE}/refunds/{refund_id}");
    let headers = AppendHeaders([(header::LOCATION, location)]);
    let answered = answer(&service, &found).await?;
    Ok((StatusCode::CREATED, headers, answered))
}

/// One refund, voided or not.
#[utoipa::path(
    get,
    path = "/refunds/{id}",
    operation_id = "get_refund",
    params(("id" = String, Path, description = "The refund")),
    responses(
        (status = 200, description = "The refund", body = RefundResource),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn get(
    State(service): State<Arc<RefundService>>,
    actor: Actor,
    path: Result<Path<String>, PathRejection>,
) -> Result<impl IntoResponse, Failure> {
    let found = service.get(key(actor, path)?).await;
    let found = found.map_err(|error| refusal(&error))?;
    answer(&service, &found).await
}

/// Replace the values of a refund whose statement is open. The same values again record nothing.
/// The version is shared by every refund of the purchase.
#[utoipa::path(
    post,
    path = "/refunds/{id}/amend",
    operation_id = "amend_refund",
    params(
        ("id" = String, Path, description = "The refund"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = AmendRefundBody,
    responses(
        (status = 200, description = "The refund as it is now", body = RefundResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`version_conflict` or `refund_voided`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`invalid_amount`, `unknown_currency`, `currency_mismatch`, `invalid_note`, `refund_before_purchase`, `refund_exceeds_purchase` or `statement_closed`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn amend(
    State(service): State<Arc<RefundService>>,
    target: Target,
    body: Result<Json<AmendRefundBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let seen = target.seen(body.version)?;
    let found = service.amend(seen.edit(), body.values.values()?).await;
    let found = found.map_err(|error| refused(&error, seen.precondition()))?;
    answer(&service, &found).await
}

/// Void a refund whose statement is open: the statement and the limit are as before it. There is
/// no way back.
#[utoipa::path(
    post,
    path = "/refunds/{id}/void",
    operation_id = "void_refund",
    params(
        ("id" = String, Path, description = "The refund"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = RefundVersionBody,
    responses(
        (status = 200, description = "The voided refund", body = RefundResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`version_conflict` or `refund_voided`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`statement_closed`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn void(
    State(service): State<Arc<RefundService>>,
    target: Target,
    body: Result<Json<RefundVersionBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let seen = target.seen(body.version)?;
    let found = service.void(seen.edit()).await;
    let found = found.map_err(|error| refused(&error, seen.precondition()))?;
    answer(&service, &found).await
}
