//! `POST .../statements/{closingDate}/payments`, `PUT .../payments/{paymentId}/voided` and
//! `PUT .../due-date`.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::extract::{Path, State};
use axum::http::{StatusCode, header};
use axum::response::{AppendHeaders, IntoResponse};
use muninn_shared::http::{API_BASE, ErrorBody, ErrorCode, Failure};

use super::StatementService;
use super::extract::{Acting, PaymentSegment};
use super::refusal::refused;
use super::resources::{StatementResource, answer};
use super::wire::{DueDateBody, PayStatementBody};
use crate::domain::PaymentId;

fn read<T>(body: Result<Json<T>, JsonRejection>) -> Result<T, Failure> {
    let body = body.map_err(|_| Failure::from(ErrorCode::InvalidRequest));
    body.map(|Json(body)| body)
}

/// Pay a closed statement, or the open one, from a bank account, in full or in part.
#[utoipa::path(
    post,
    path = "/cards/{id}/statements/{closing}/payments",
    operation_id = "pay_statement",
    params(
        ("id" = String, Path, description = "The card"),
        ("closing" = String, Path, description = "The closing date"),
        ("If-Match" = String, Header, description = "The version seen, quoted"),
    ),
    request_body = PayStatementBody,
    responses(
        (status = 201, description = "The statement with the new payment, which `Location` names", body = StatementResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`already_exists`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`statement_open`, `invalid_amount`, `unknown_currency`, `currency_mismatch`, `unknown_account`, `account_archived`, `payment_date_outside_statement`, `carry_before_closing`, `payment_exceeds_outstanding` or `carry_below_remainder`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn pay(
    State(service): State<Arc<StatementService>>,
    acting: Acting,
    body: Result<Json<PayStatementBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let seen = acting.target()?;
    let proposal = body.proposal(acting.closing())?;
    let location = payment_url(&acting, body.payment_id()?);
    let found = service.pay(seen.target(), proposal).await;
    let found = found.map_err(|error| refused(&error, seen.precondition()))?;
    let headers = AppendHeaders([(header::LOCATION, location)]);
    Ok((StatusCode::CREATED, headers, answer(&found)))
}

fn payment_url(acting: &Acting, payment_id: PaymentId) -> String {
    let (card_id, closing) = (acting.card_id(), acting.closing());
    format!("{API_BASE}/cards/{card_id}/statements/{closing}/payments/{payment_id}")
}

/// Undo a payment, for good.
#[utoipa::path(
    put,
    path = "/cards/{id}/statements/{closing}/payments/{paymentId}/voided",
    operation_id = "void_statement_payment",
    params(
        ("id" = String, Path, description = "The card"),
        ("closing" = String, Path, description = "The closing date"),
        ("paymentId" = String, Path, description = "The payment"),
        ("If-Match" = String, Header, description = "The version seen, quoted"),
    ),
    responses(
        (status = 200, description = "The statement as it is now", body = StatementResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`payment_voided` or `next_statement_paid`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn void_payment(
    State(service): State<Arc<StatementService>>,
    acting: Acting,
    payment: Result<Path<PaymentSegment>, PathRejection>,
) -> Result<impl IntoResponse, Failure> {
    let payment_id = PaymentSegment::parsed(payment)?;
    let seen = acting.target()?;
    let found = service.void_payment(seen.target(), payment_id).await;
    let found = found.map_err(|error| refused(&error, seen.precondition()))?;
    Ok(answer(&found))
}

/// Set when one statement is due.
#[utoipa::path(
    put,
    path = "/cards/{id}/statements/{closing}/due-date",
    operation_id = "change_statement_due_date",
    params(
        ("id" = String, Path, description = "The card"),
        ("closing" = String, Path, description = "The closing date"),
        ("If-Match" = String, Header, description = "The version seen, quoted"),
    ),
    request_body = DueDateBody,
    responses(
        (status = 200, description = "The statement as it is now", body = StatementResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`due_date_before_closing`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn change_due_date(
    State(service): State<Arc<StatementService>>,
    acting: Acting,
    body: Result<Json<DueDateBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let seen = acting.target()?;
    let found = service.change_due(seen.target(), body.due()?).await;
    let found = found.map_err(|error| refused(&error, seen.precondition()))?;
    Ok(answer(&found))
}
