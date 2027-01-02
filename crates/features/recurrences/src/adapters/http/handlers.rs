//! Declare, read and edit recurrences.

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, header};
use axum::response::{AppendHeaders, IntoResponse};
use muninn_shared::http::{API_BASE, ErrorBody, ErrorCode, Failure, etag};
use std::sync::Arc;

use super::RecurrenceService;
use super::extract::{Caller, Named, Target, key};
use super::refusal::{refusal, refused};
use super::wire::{
    DateList, DatesAsked, DeclareBody, EditBody, ListAsked, RecurrenceList, RecurrenceResource,
};
use crate::application::RecurrenceView;

type Service = State<Arc<RecurrenceService>>;

/// What was read of a request, or the refusal of all of it.
pub(super) fn read<T, R>(found: Result<T, R>) -> Result<T, Failure> {
    found.map_err(|_| ErrorCode::InvalidRequest.into())
}

/// A recurrence as the answer to a request for it, with its `ETag`.
pub(super) fn answer(view: &RecurrenceView) -> Result<impl IntoResponse + use<>, Failure> {
    let headers = AppendHeaders([(header::ETAG, etag(view.profile().version()))]);
    Ok((headers, Json(RecurrenceResource::from_view(view)?)))
}

#[utoipa::path(
    post, path = "/recurrences", operation_id = "declare_recurrence",
    request_body = DeclareBody,
    responses(
        (status = 201, body = RecurrenceResource, description = "Declared"),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 409, description = "`already_exists`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "A value, record or rule that is refused", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    ),
)]
pub(super) async fn declare(
    State(service): Service,
    caller: Caller,
    body: Result<Json<DeclareBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let Json(body) = read(body)?;
    let recurrence_id = body.recurrence_id()?;
    let declared = service.declare(caller.about(recurrence_id), body.declaration()?);
    let view = declared.await.map_err(|error| refusal(&error))?;
    let location = format!("{API_BASE}/recurrences/{recurrence_id}");
    let headers = AppendHeaders([(header::LOCATION, location)]);
    Ok((StatusCode::CREATED, headers, answer(&view)?))
}

#[utoipa::path(
    get, path = "/recurrences", operation_id = "list_recurrences",
    params(ListAsked),
    responses(
        (status = 200, body = RecurrenceList),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    ),
)]
pub(super) async fn list(
    State(service): Service,
    caller: Caller,
    asked: Result<Query<ListAsked>, QueryRejection>,
) -> Result<Json<RecurrenceList>, Failure> {
    let Query(asked) = read(asked)?;
    let owner = caller.actor().user();
    let page = service.list(owner, asked.query()?).await;
    let page = page.map_err(|error| refusal(&error))?;
    RecurrenceList::from_page(&page).map(Json)
}

#[utoipa::path(
    get, path = "/recurrences/{id}", operation_id = "get_recurrence",
    params(("id" = String, Path, description = "The recurrence")),
    responses(
        (status = 200, body = RecurrenceResource),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    ),
)]
pub(super) async fn show(
    State(service): Service,
    caller: Caller,
    path: Result<Path<String>, PathRejection>,
) -> Result<impl IntoResponse, Failure> {
    let found = service.get(key(caller.actor(), path)?).await;
    let view = found.map_err(|error| refusal(&error))?;
    answer(&view)
}

#[utoipa::path(
    put, path = "/recurrences/{id}", operation_id = "edit_recurrence",
    params(
        ("id" = String, Path, description = "The recurrence"),
        ("If-Match" = String, Header, description = "The `ETag` last seen"),
    ),
    request_body = EditBody,
    responses(
        (status = 200, body = RecurrenceResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`version_conflict` or `recurrence_ended`", body = ErrorBody),
        (status = 412, description = "`version_conflict`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "A value, record or rule that is refused", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    ),
)]
pub(super) async fn edit(
    State(service): Service,
    target: Target,
    body: Result<Json<EditBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let seen = target.seen()?;
    let Json(body) = read(body)?;
    let edited = service.edit(target.change(seen), body.request()?).await;
    let view = edited.map_err(|error| refused(&error, seen))?;
    answer(&view)
}

#[utoipa::path(
    get, path = "/recurrences/{id}/dates", operation_id = "list_recurrence_dates",
    params(("id" = String, Path, description = "The recurrence"), DatesAsked),
    responses(
        (status = 200, body = DateList),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    ),
)]
pub(super) async fn dates(
    State(service): Service,
    named: Named,
    asked: Result<Query<DatesAsked>, QueryRejection>,
) -> Result<Json<DateList>, Failure> {
    let Query(asked) = read(asked)?;
    let found = service.dates(named.key(), asked.range()?).await;
    let found = found.map_err(|error| refusal(&error))?;
    Ok(Json(DateList::from(found)))
}
