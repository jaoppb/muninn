//! Pause, resume and end a recurrence: each is a state with an address (ADR 0017). A pause and
//! an end say what becomes of the overdue occurrences, when there are any.

use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::State;
use axum::response::IntoResponse;
use muninn_shared::http::{ErrorBody, Failure};

use super::RecurrenceService;
use super::extract::Target;
use super::handlers::answer;
use super::refusal::refused;
use super::wire::StopBody;

type Service = State<Arc<RecurrenceService>>;

#[utoipa::path(
    put, path = "/recurrences/{id}/paused", operation_id = "pause_recurrence",
    params(
        ("id" = String, Path, description = "The recurrence"),
        ("If-Match" = String, Header, description = "The `ETag` last seen"),
    ),
    request_body(content = Option<StopBody>, description = "Left out when no occurrence is overdue"),
    responses(
        (status = 200, body = super::wire::RecurrenceResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`recurrence_already_paused` or `recurrence_ended`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 412, description = "`version_conflict`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`overdue_choice_required`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    ),
)]
pub(super) async fn pause(
    State(service): Service,
    target: Target,
    body: Bytes,
) -> Result<impl IntoResponse, Failure> {
    let seen = target.seen()?;
    let choice = StopBody::choice(&body)?;
    let view = service.pause(target.change(seen), choice).await;
    let view = view.map_err(|error| refused(&error, seen))?;
    answer(&view)
}

#[utoipa::path(
    delete, path = "/recurrences/{id}/paused", operation_id = "resume_recurrence",
    params(
        ("id" = String, Path, description = "The recurrence"),
        ("If-Match" = String, Header, description = "The `ETag` last seen"),
    ),
    responses(
        (status = 200, body = super::wire::RecurrenceResource),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`recurrence_not_paused` or `recurrence_ended`", body = ErrorBody),
        (status = 412, description = "`version_conflict`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    ),
)]
pub(super) async fn resume(
    State(service): Service,
    target: Target,
) -> Result<impl IntoResponse, Failure> {
    let seen = target.seen()?;
    let view = service.resume(target.change(seen)).await;
    let view = view.map_err(|error| refused(&error, seen))?;
    answer(&view)
}

#[utoipa::path(
    put, path = "/recurrences/{id}/ended", operation_id = "end_recurrence",
    params(
        ("id" = String, Path, description = "The recurrence"),
        ("If-Match" = String, Header, description = "The `ETag` last seen"),
    ),
    request_body(content = Option<StopBody>, description = "Left out when no occurrence is overdue"),
    responses(
        (status = 200, body = super::wire::RecurrenceResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`recurrence_ended`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 412, description = "`version_conflict`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`overdue_choice_required`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    ),
)]
pub(super) async fn end(
    State(service): Service,
    target: Target,
    body: Bytes,
) -> Result<impl IntoResponse, Failure> {
    let seen = target.seen()?;
    let choice = StopBody::choice(&body)?;
    let view = service.end(target.change(seen), choice).await;
    let view = view.map_err(|error| refused(&error, seen))?;
    answer(&view)
}
