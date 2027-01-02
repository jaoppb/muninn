//! The JSON of the routes.

use axum::Json;
use axum::http::header;
use axum::response::{AppendHeaders, IntoResponse};
use muninn_core::event_store::StreamVersion;
use muninn_shared::http::etag;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::domain::ZoneSettings;

/// The zone to follow.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ChooseTimeZoneBody {
    /// A name of the IANA time zone database, aliases included, like `America/Sao_Paulo`.
    pub(super) zone: String,
}

/// A person's time zone.
#[derive(Serialize, ToSchema)]
pub(super) struct TimeZonePreferenceResource {
    /// What the person chose, `null` to follow the server's default.
    #[schema(required = true)]
    chosen: Option<String>,
    /// The server's default.
    default: String,
    /// The zone their days follow.
    effective: String,
    /// 0 before the first choice.
    version: u64,
}

impl From<&ZoneSettings> for TimeZonePreferenceResource {
    fn from(settings: &ZoneSettings) -> Self {
        let choice = settings.choice();
        Self {
            chosen: choice.zone().map(ToString::to_string),
            default: settings.default_zone().to_string(),
            effective: settings.effective().to_string(),
            version: choice.version().map_or(0, |version| version.get().get()),
        }
    }
}

/// The settings as the answer to a request for them, with their `ETag`.
pub(super) fn answer(settings: &ZoneSettings) -> impl IntoResponse + use<> {
    let seen = settings.choice().version();
    let tag = seen.map_or_else(
        || "\"0\"".to_owned(),
        |version: StreamVersion| etag(version),
    );
    let headers = AppendHeaders([(header::ETAG, tag)]);
    (headers, Json(TimeZonePreferenceResource::from(settings)))
}
