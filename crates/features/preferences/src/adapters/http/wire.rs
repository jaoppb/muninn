//! The JSON of the routes, and the resources built from the domain.

use axum::Json;
use axum::http::header;
use axum::response::{AppendHeaders, IntoResponse};
use muninn_core::locale::Locale;
use muninn_shared::http::{
    LocalePreferenceResource, LocaleTag, ThemePreferenceResource, ThemeTag,
    TimeZonePreferenceResource,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::domain::{Display, Theme, ZoneSettings};

/// The zone to follow.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ChooseTimeZoneBody {
    /// A name of the IANA time zone database, aliases included, like `America/Sao_Paulo`.
    pub(super) zone: String,
}

/// The language to use.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ChooseLocaleBody {
    /// The language.
    pub(super) chosen: LocaleTag,
}

/// The theme to use.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ChooseThemeBody {
    /// The theme.
    pub(super) chosen: ThemeTag,
}

pub(super) const fn theme(tag: ThemeTag) -> Theme {
    match tag {
        ThemeTag::Light => Theme::Light,
        ThemeTag::Dark => Theme::Dark,
        ThemeTag::System => Theme::System,
    }
}

const fn theme_tag(theme: Theme) -> ThemeTag {
    match theme {
        Theme::Light => ThemeTag::Light,
        Theme::Dark => ThemeTag::Dark,
        Theme::System => ThemeTag::System,
    }
}

/// The language of `display`, `registered` until the person chooses one.
pub(super) fn locale_resource(display: Display, registered: Locale) -> LocalePreferenceResource {
    let pick = display.locale();
    let chosen = pick.map(|pick| LocaleTag::from(pick.value()));
    let effective = chosen.unwrap_or_else(|| registered.into());
    let version = pick.map_or(0, |pick| pick.version().get().get());
    LocalePreferenceResource::new(chosen, effective, version)
}

/// The theme of `display`, `system` until the person chooses one.
pub(super) fn theme_resource(display: Display) -> ThemePreferenceResource {
    let pick = display.theme();
    let chosen = pick.map(|pick| theme_tag(pick.value()));
    let effective = chosen.unwrap_or(ThemeTag::System);
    let version = pick.map_or(0, |pick| pick.version().get().get());
    ThemePreferenceResource::new(chosen, effective, version)
}

pub(super) fn zone_resource(settings: &ZoneSettings) -> TimeZonePreferenceResource {
    let choice = settings.choice();
    let chosen = choice.zone().map(ToString::to_string);
    let default = settings.default_zone().to_string();
    let effective = settings.effective().to_string();
    let version = choice.version().map_or(0, |version| version.get().get());
    TimeZonePreferenceResource::new(chosen, default, effective).after(version)
}

/// A resource with the `ETag` of its `version`.
pub(super) fn tagged<T: Serialize>(version: u64, resource: T) -> impl IntoResponse + use<T> {
    let headers = AppendHeaders([(header::ETAG, format!("\"{version}\""))]);
    (headers, Json(resource))
}

/// The zone settings as the answer to a request for them.
pub(super) fn answer(settings: &ZoneSettings) -> impl IntoResponse + use<> {
    let resource = zone_resource(settings);
    tagged(resource.version(), resource)
}
