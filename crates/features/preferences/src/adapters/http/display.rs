//! Read every preference, and choose the language and the theme.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Extension, State};
use axum::response::IntoResponse;
use muninn_shared::http::{
    Actor, ErrorBody, ErrorCode, Failure, LocalePreferenceResource, PreferencesResource,
    ThemePreferenceResource,
};

use super::PreferenceService;
use super::extract::{Localized, Writer};
use super::refusal::refusal;
use super::snapshot::{RegisteredLocale, snapshot};
use super::wire::{
    ChooseLocaleBody, ChooseThemeBody, locale_resource, tagged, theme, theme_resource,
};
use crate::domain::DisplayEvent;

/// Your language, theme and time zone.
#[utoipa::path(
    get,
    path = "/preferences",
    operation_id = "read_preferences",
    responses(
        (status = 200, description = "The preferences as they are now", body = PreferencesResource),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn read(
    State(service): State<Arc<PreferenceService>>,
    Extension(registered): Extension<RegisteredLocale>,
    actor: Actor,
) -> Result<Json<PreferencesResource>, Failure> {
    let found = snapshot(&service, actor.user(), registered).await?;
    Ok(Json(found))
}

/// Choose your language.
#[utoipa::path(
    put,
    path = "/preferences/locale",
    operation_id = "choose_locale",
    params(("If-Match" = String, Header, description = "The version seen, quoted")),
    request_body = ChooseLocaleBody,
    responses(
        (status = 200, description = "The language as it is now", body = LocalePreferenceResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn choose_locale(
    shown: Localized,
    writer: Writer,
    body: Result<Json<ChooseLocaleBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let Json(body) = body.map_err(|_| ErrorCode::InvalidRequest)?;
    let asked = writer.picking(DisplayEvent::LocaleChosen(body.chosen.into()))?;
    let found = shown.service().pick(asked).await;
    let found = found.map_err(|error| refusal(&error))?;
    let resource = locale_resource(found, shown.registered().locale());
    Ok(tagged(resource.version(), resource))
}

/// Choose your theme.
#[utoipa::path(
    put,
    path = "/preferences/theme",
    operation_id = "choose_theme",
    params(("If-Match" = String, Header, description = "The version seen, quoted")),
    request_body = ChooseThemeBody,
    responses(
        (status = 200, description = "The theme as it is now", body = ThemePreferenceResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`origin_refused` or `invalid_csrf_token`", body = ErrorBody),
        (status = 412, description = "`precondition_failed`", body = ErrorBody),
        (status = 413, description = "`payload_too_large`", body = ErrorBody),
        (status = 415, description = "`unsupported_media_type`", body = ErrorBody),
        (status = 428, description = "`precondition_required`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn choose_theme(
    State(service): State<Arc<PreferenceService>>,
    writer: Writer,
    body: Result<Json<ChooseThemeBody>, JsonRejection>,
) -> Result<impl IntoResponse, Failure> {
    let Json(body) = body.map_err(|_| ErrorCode::InvalidRequest)?;
    let asked = writer.picking(DisplayEvent::ThemeChosen(theme(body.chosen)))?;
    let found = service.pick(asked).await;
    let found = found.map_err(|error| refusal(&error))?;
    let resource = theme_resource(found);
    Ok(tagged(resource.version(), resource))
}
