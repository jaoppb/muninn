//! Confirm, adjust and skip an occurrence: each is a state with an address (ADR 0017). Every
//! change states the version of the recurrence in `If-Match`.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::response::IntoResponse;
use muninn_shared::http::{ErrorBody, Failure};

use super::RecurrenceService;
use super::extract::{Spot, Target};
use super::handlers::{answer as recurrence, read};
use super::occurrences::answer;
use super::refusal::refused;
use super::wire::{AdjustBody, ConfirmBody, OccurrenceResource, RecurrenceResource};

type Service = State<Arc<RecurrenceService>>;

#[utoipa::path(
    put, path = "/recurrences/{id}/occurrences/{period}/confirmed", operation_id = "confirm_occurrence",
    params(
        ("id" = String, Path, description = "The recurrence"),
        ("period" = String, Path, description = "The month (`2027-03`) or ISO week (`2027-W10`)"),
        ("If-Match" = String, Header, description = "The `ETag` of the recurrence last seen"),
    ),
    request_body = ConfirmBody,
    responses(
        (status = 200, body = OccurrenceResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`occurrence_confirmed`, `occurrence_skipped` or `already_exists`", body = ErrorBody),
        (status = 412, description = "`version_conflict`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "What the entry refuses, with the code an entry gets", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    ),
)]
pub(super) async fn confirm(
    State(service): Service,
    spot: Spot,
    body: Result<Json<ConfirmBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let seen = spot.seen()?;
    let Json(body) = read(body)?;
    let view = service.confirm(spot.change(seen), body.entry()?).await;
    let view = view.map_err(|error| refused(&error, seen))?;
    Ok(answer(&view))
}

#[utoipa::path(
    put, path = "/recurrences/{id}/occurrences/{period}/adjustment", operation_id = "adjust_occurrence",
    params(
        ("id" = String, Path, description = "The recurrence"),
        ("period" = String, Path, description = "The month (`2027-03`) or ISO week (`2027-W10`)"),
        ("If-Match" = String, Header, description = "The `ETag` of the recurrence last seen"),
    ),
    request_body = AdjustBody,
    responses(
        (status = 200, body = OccurrenceResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`occurrence_confirmed` or `occurrence_skipped`", body = ErrorBody),
        (status = 412, description = "`version_conflict`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`unknown_currency`, `invalid_amount` or `currency_mismatch`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    ),
)]
pub(super) async fn adjust(
    State(service): Service,
    spot: Spot,
    body: Result<Json<AdjustBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let seen = spot.seen()?;
    let Json(body) = read(body)?;
    let view = service.adjust(spot.change(seen), body.adjustment()?).await;
    let view = view.map_err(|error| refused(&error, seen))?;
    Ok(answer(&view))
}

#[utoipa::path(
    delete, path = "/recurrences/{id}/occurrences/{period}/adjustment", operation_id = "unadjust_occurrence",
    params(
        ("id" = String, Path, description = "The recurrence"),
        ("period" = String, Path, description = "The month (`2027-03`) or ISO week (`2027-W10`)"),
        ("If-Match" = String, Header, description = "The `ETag` of the recurrence last seen"),
    ),
    responses(
        (status = 200, body = OccurrenceResource),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`occurrence_confirmed` or `occurrence_skipped`", body = ErrorBody),
        (status = 412, description = "`version_conflict`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    ),
)]
pub(super) async fn unadjust(
    State(service): Service,
    spot: Spot,
) -> Result<impl IntoResponse, Failure> {
    let seen = spot.seen()?;
    let view = service.unadjust(spot.change(seen)).await;
    let view = view.map_err(|error| refused(&error, seen))?;
    Ok(answer(&view))
}

#[utoipa::path(
    put, path = "/recurrences/{id}/occurrences/{period}/skipped", operation_id = "skip_occurrence",
    params(
        ("id" = String, Path, description = "The recurrence"),
        ("period" = String, Path, description = "The month (`2027-03`) or ISO week (`2027-W10`)"),
        ("If-Match" = String, Header, description = "The `ETag` of the recurrence last seen"),
    ),
    responses(
        (status = 200, body = OccurrenceResource),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`occurrence_confirmed` or `occurrence_skipped`", body = ErrorBody),
        (status = 412, description = "`version_conflict`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    ),
)]
pub(super) async fn skip(
    State(service): Service,
    spot: Spot,
) -> Result<impl IntoResponse, Failure> {
    let seen = spot.seen()?;
    let view = service.skip(spot.change(seen)).await;
    let view = view.map_err(|error| refused(&error, seen))?;
    Ok(answer(&view))
}

#[utoipa::path(
    delete, path = "/recurrences/{id}/occurrences/{period}/skipped", operation_id = "undo_occurrence_skip",
    params(
        ("id" = String, Path, description = "The recurrence"),
        ("period" = String, Path, description = "The month (`2027-03`) or ISO week (`2027-W10`)"),
        ("If-Match" = String, Header, description = "The `ETag` of the recurrence last seen"),
    ),
    responses(
        (status = 200, body = OccurrenceResource),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`occurrence_not_skipped`", body = ErrorBody),
        (status = 412, description = "`version_conflict`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    ),
)]
pub(super) async fn undo_skip(
    State(service): Service,
    spot: Spot,
) -> Result<impl IntoResponse, Failure> {
    let seen = spot.seen()?;
    let view = service.undo_skip(spot.change(seen)).await;
    let view = view.map_err(|error| refused(&error, seen))?;
    Ok(answer(&view))
}

#[utoipa::path(
    put, path = "/recurrences/{id}/overdue/skipped", operation_id = "skip_overdue_occurrences",
    params(
        ("id" = String, Path, description = "The recurrence"),
        ("If-Match" = String, Header, description = "The `ETag` of the recurrence last seen"),
    ),
    responses(
        (status = 200, body = RecurrenceResource),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 412, description = "`version_conflict`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    ),
)]
pub(super) async fn skip_overdue(
    State(service): Service,
    target: Target,
) -> Result<impl IntoResponse, Failure> {
    let seen = target.seen()?;
    let view = service.skip_overdue(target.change(seen)).await;
    let view = view.map_err(|error| refused(&error, seen))?;
    recurrence(&view)
}
