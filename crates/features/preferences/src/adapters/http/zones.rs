//! The names a time zone may be chosen by.

use axum::Json;
use axum::extract::Query;
use axum::extract::rejection::QueryRejection;
use muninn_core::calendar::TimeZone;
use muninn_shared::http::{Actor, ErrorBody, ErrorCode, Failure};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

const DEFAULT_SIZE: u32 = 50;
const LARGEST_SIZE: u32 = 100;

/// Which part of the list.
#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub(super) struct ListTimeZones {
    /// How many, from 1 to 100. 50 when absent.
    limit: Option<u32>,
    /// The `next` of the page before.
    cursor: Option<String>,
}

/// A page of time zone names, A to Z.
#[derive(Serialize, ToSchema)]
pub(super) struct TimeZoneList {
    items: Vec<String>,
    /// The `cursor` of the next page, `null` on the last one.
    #[schema(required = true)]
    next: Option<String>,
}

impl ListTimeZones {
    fn page(&self) -> Result<TimeZoneList, Failure> {
        let size = self.limit.unwrap_or(DEFAULT_SIZE);
        let allowed = (1..=LARGEST_SIZE).contains(&size).then_some(size);
        let size = allowed.ok_or_else(|| ErrorCode::InvalidRequest.naming("limit"))?;
        let size = usize::try_from(size).map_err(|_| ErrorCode::InternalError)?;
        Ok(self.after(size))
    }

    fn after(&self, size: usize) -> TimeZoneList {
        let seen = self.cursor.as_deref();
        let mut items: Vec<String> = TimeZone::names()
            .into_iter()
            .filter(|name| seen.is_none_or(|seen| name.as_str() > seen))
            .take(size.saturating_add(1))
            .collect();
        let more = items.len() > size;
        items.truncate(size);
        let next = more.then(|| items.last().cloned()).flatten();
        TimeZoneList { items, next }
    }
}

/// The time zones that can be chosen.
#[utoipa::path(
    get,
    path = "/time-zones",
    operation_id = "list_time_zones",
    params(ListTimeZones),
    responses(
        (status = 200, description = "A page of names", body = TimeZoneList),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
    )
)]
pub(super) async fn list(
    _actor: Actor,
    query: Result<Query<ListTimeZones>, QueryRejection>,
) -> Result<Json<TimeZoneList>, Failure> {
    let Query(query) = query.map_err(|_| ErrorCode::InvalidRequest)?;
    query.page().map(Json)
}
