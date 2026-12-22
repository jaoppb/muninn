//! `GET /tags`, `POST /tags` and `GET /tags/{id}`.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, header};
use axum::response::{AppendHeaders, IntoResponse};
use muninn_shared::http::{Actor, ErrorBody, ErrorCode, Failure};

use super::TagService;
use super::extract::{Caller, key};
use super::refusal::refusal;
use super::wire::{CreateTagBody, ListTags, TagList, TagResource, answer, name, tag_id};

/// The person's tags, newest first.
#[utoipa::path(
    get,
    path = "/tags",
    params(ListTags),
    responses(
        (status = 200, description = "One page", body = TagList),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn list(
    State(service): State<Arc<TagService>>,
    actor: Actor,
    asked: Result<Query<ListTags>, QueryRejection>,
) -> Result<Json<TagList>, Failure> {
    let Query(asked) = asked.map_err(|_| Failure::from(ErrorCode::InvalidRequest))?;
    let page = service.list(actor.user(), asked.query()?).await;
    let page = page.map_err(|error| refusal(&error))?;
    Ok(Json(TagList::from(&page)))
}

/// Create a tag.
#[utoipa::path(
    post,
    path = "/tags",
    request_body = CreateTagBody,
    responses(
        (status = 201, description = "The new tag", body = TagResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 409, description = "`name_taken` or `already_exists`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`invalid_name`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn create(
    State(service): State<Arc<TagService>>,
    caller: Caller,
    body: Result<Json<CreateTagBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let Json(body) = body.map_err(|_| Failure::from(ErrorCode::InvalidRequest))?;
    let tag_id = tag_id(&body.tag_id).ok_or_else(|| ErrorCode::InvalidRequest.naming("id"))?;
    let request = caller.about(tag_id);
    let tag = service.create(request, name(&body.name)?).await;
    let tag = tag.map_err(|error| refusal(&error))?;
    let location = format!("/api/v1/tags/{tag_id}");
    let headers = AppendHeaders([(header::LOCATION, location)]);
    Ok((StatusCode::CREATED, headers, answer(&tag)))
}

/// One tag.
#[utoipa::path(
    get,
    path = "/tags/{id}",
    params(("id" = String, Path, description = "The tag")),
    responses(
        (status = 200, description = "The tag", body = TagResource),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn get(
    State(service): State<Arc<TagService>>,
    actor: Actor,
    path: Result<Path<String>, PathRejection>,
) -> Result<impl IntoResponse, Failure> {
    let tag = service.get(key(actor, path)?).await;
    let tag = tag.map_err(|error| refusal(&error))?;
    Ok(answer(&tag))
}
