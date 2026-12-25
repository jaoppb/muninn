//! A point in time on the wire: RFC 3339 in UTC with milliseconds (ADR 0017).

use muninn_core::calendar::Instant;
use serde::Serialize;
use utoipa::ToSchema;

/// A date-time, such as `2026-03-10T12:30:05.007Z`.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[schema(value_type = String, format = DateTime)]
pub struct Timestamp(String);

impl From<Instant> for Timestamp {
    fn from(instant: Instant) -> Self {
        Self(instant.to_string())
    }
}
