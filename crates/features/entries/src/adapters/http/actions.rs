//! `POST /tags/{id}/{rename,archive,unarchive}`.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::response::IntoResponse;
use muninn_shared::http::{ErrorBody, ErrorCode, Failure};

use super::TagService;
use super::extract::Target;
use super::refusal::refused;
use super::wire::{RenameTagBody, TagResource, VersionBody, answer, name};
use crate::application::Edit;

fn read<T>(body: Result<Json<T>, JsonRejection>) -> Result<T, Failure> {
    let body = body.map_err(|_| Failure::from(ErrorCode::InvalidRequest));
    body.map(|Json(body)| body)
}

/// Rename a tag, everywhere it is used.
#[utoipa::path(
    post,
    path = "/tags/{id}/rename",
    params(
        ("id" = String, Path, description = "The tag"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = RenameTagBody,
    responses(
        (status = 200, description = "The tag as it is now", body = TagResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`version_conflict` or `name_taken`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`invalid_name`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn rename(
    State(service): State<Arc<TagService>>,
    target: Target,
    body: Result<Json<RenameTagBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let body = read(body)?;
    let seen = target.seen(body.version)?;
    let edit = Edit::new(target.request(), seen.version());
    let tag = service.rename(edit, name(&body.name)?).await;
    Ok(answer(&tag.map_err(|error| refused(&error, seen))?))
}

/// Stop offering a tag for new entries. It stays on old ones.
#[utoipa::path(
    post,
    path = "/tags/{id}/archive",
    params(
        ("id" = String, Path, description = "The tag"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = VersionBody,
    responses(
        (status = 200, description = "The tag as it is now", body = TagResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`version_conflict`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`tag_already_archived`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn archive(
    State(service): State<Arc<TagService>>,
    target: Target,
    body: Result<Json<VersionBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let seen = target.seen(read(body)?.version)?;
    let edit = Edit::new(target.request(), seen.version());
    let tag = service.archive(edit).await;
    Ok(answer(&tag.map_err(|error| refused(&error, seen))?))
}

/// Offer an archived tag again.
#[utoipa::path(
    post,
    path = "/tags/{id}/unarchive",
    params(
        ("id" = String, Path, description = "The tag"),
        ("If-Match" = Option<String>, Header, description = "The version seen, quoted"),
    ),
    request_body = VersionBody,
    responses(
        (status = 200, description = "The tag as it is now", body = TagResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 404, description = "`not_found`", body = ErrorBody),
        (status = 409, description = "`version_conflict`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`tag_not_archived`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn unarchive(
    State(service): State<Arc<TagService>>,
    target: Target,
    body: Result<Json<VersionBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let seen = target.seen(read(body)?.version)?;
    let edit = Edit::new(target.request(), seen.version());
    let tag = service.unarchive(edit).await;
    Ok(answer(&tag.map_err(|error| refused(&error, seen))?))
}
