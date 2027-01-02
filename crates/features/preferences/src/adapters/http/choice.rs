//! Read, choose and clear the signed-in person's time zone.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::response::IntoResponse;
use muninn_core::calendar::TimeZone;
use muninn_shared::http::{Actor, ErrorBody, ErrorCode, Failure};

use super::PreferenceService;
use super::extract::Writer;
use super::refusal::{port, refusal};
use super::wire::{ChooseTimeZoneBody, TimeZonePreferenceResource, answer};
use crate::application::Choosing;

/// Stores the choice and answers what it left.
async fn change(
    service: &PreferenceService,
    asked: Choosing,
) -> Result<impl IntoResponse + use<>, Failure> {
    let found = service.choose(asked).await;
    let found = found.map_err(|error| refusal(&error))?;
    Ok(answer(&found))
}

/// Your time zone, and the server's default.
#[utoipa::path(
    get,
    path = "/preferences/time-zone",
    operation_id = "read_time_zone",
    responses(
        (status = 200, description = "The zone as it is now", body = TimeZonePreferenceResource),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn read(
    State(service): State<Arc<PreferenceService>>,
    actor: Actor,
) -> Result<impl IntoResponse, Failure> {
    let found = service.settings(actor.user()).await;
    let found = found.map_err(|error| port(&error))?;
    Ok(answer(&found))
}

/// Choose the time zone your days follow. A day already reached is never taken back.
#[utoipa::path(
    put,
    path = "/preferences/time-zone",
    operation_id = "choose_time_zone",
    params(("If-Match" = String, Header, description = "The version seen, quoted")),
    request_body = ChooseTimeZoneBody,
    responses(
        (status = 200, description = "The zone as it is now", body = TimeZonePreferenceResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 422, description = "`unknown_time_zone`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn choose(
    State(service): State<Arc<PreferenceService>>,
    writer: Writer,
    body: Result<Json<ChooseTimeZoneBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let Json(body) = body.map_err(|_| ErrorCode::InvalidRequest)?;
    let zone: TimeZone = body
        .zone
        .parse()
        .map_err(|_| ErrorCode::UnknownTimeZone.naming("zone"))?;
    change(&service, writer.choosing(Some(zone))?).await
}

/// Follow the server's default time zone again.
#[utoipa::path(
    delete,
    path = "/preferences/time-zone",
    operation_id = "clear_time_zone",
    params(("If-Match" = String, Header, description = "The version seen, quoted")),
    responses(
        (status = 200, description = "The zone as it is now", body = TimeZonePreferenceResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn clear(
    State(service): State<Arc<PreferenceService>>,
    writer: Writer,
) -> Result<impl IntoResponse, Failure> {
    change(&service, writer.choosing(None)?).await
}
