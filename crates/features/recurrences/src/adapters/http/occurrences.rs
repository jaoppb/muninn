//! Read occurrences: those of one recurrence, and what the person has to look at.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};
use axum::http::header;
use axum::response::{AppendHeaders, IntoResponse};
use muninn_shared::http::{ErrorBody, Failure, etag};

use super::RecurrenceService;
use super::extract::{Caller, Named, Spot};
use super::handlers::read;
use super::refusal::refusal;
use super::wire::{DatesAsked, OccurrenceList, OccurrenceResource, UpcomingAsked};
use crate::application::OccurrenceView;

type Service = State<Arc<RecurrenceService>>;

/// An occurrence as the answer to a request for it, with the `ETag` of its recurrence.
pub(super) fn answer(view: &OccurrenceView) -> impl IntoResponse + use<> {
    let headers = AppendHeaders([(header::ETAG, etag(view.place().version()))]);
    (headers, Json(OccurrenceResource::from(view)))
}

#[utoipa::path(
    get, path = "/recurrences/{id}/occurrences", operation_id = "list_recurrence_occurrences",
    params(("id" = String, Path, description = "The recurrence"), DatesAsked),
    responses(
        (status = 200, body = OccurrenceList, description = "Pending, confirmed and skipped"),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    ),
)]
pub(super) async fn list(
    State(service): Service,
    named: Named,
    asked: Result<Query<DatesAsked>, QueryRejection>,
) -> Result<Json<OccurrenceList>, Failure> {
    let Query(asked) = read(asked)?;
    let found = service.occurrences(named.key(), asked.range()?).await;
    let found = found.map_err(|error| refusal(&error))?;
    Ok(Json(OccurrenceList::from(found.as_slice())))
}

#[utoipa::path(
    get, path = "/recurrences/{id}/occurrences/{period}", operation_id = "get_occurrence",
    params(
        ("id" = String, Path, description = "The recurrence"),
        ("period" = String, Path, description = "The month (`2027-03`) or ISO week (`2027-W10`)"),
    ),
    responses(
        (status = 200, body = OccurrenceResource),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    ),
)]
pub(super) async fn show(
    State(service): Service,
    spot: Spot,
) -> Result<impl IntoResponse, Failure> {
    let found = service.occurrence(spot.key(), spot.period()).await;
    let view = found.map_err(|error| refusal(&error))?;
    Ok(answer(&view))
}

#[utoipa::path(
    get, path = "/occurrences", operation_id = "list_upcoming_occurrences",
    params(UpcomingAsked),
    responses(
        (
            status = 200, body = OccurrenceList,
            description = "Every overdue occurrence, then the pending ones of the days asked for",
        ),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    ),
)]
pub(super) async fn upcoming(
    State(service): Service,
    caller: Caller,
    asked: Result<Query<UpcomingAsked>, QueryRejection>,
) -> Result<Json<OccurrenceList>, Failure> {
    let Query(asked) = read(asked)?;
    let found = service.upcoming(caller.actor().user(), asked.days()?).await;
    let found = found.map_err(|error| refusal(&error))?;
    Ok(Json(OccurrenceList::from(found.as_slice())))
}
