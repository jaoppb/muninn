//! A record shown inside another: one shape, wherever it appears (ADR 0018).

use serde::Serialize;
use utoipa::ToSchema;

use super::{LookResource, Timestamp};

/// A record as another answer shows it.
#[derive(Debug, Serialize, ToSchema)]
pub struct RecordRef {
    #[serde(rename = "id")]
    record_id: String,
    /// Its current name.
    name: String,
    look: LookResource,
    /// When it was archived, `null` while it is not.
    #[serde(rename = "archivedAt")]
    #[schema(required = true)]
    archived_at: Option<Timestamp>,
}

impl RecordRef {
    /// The record `id`, called `name`, not archived.
    #[must_use]
    pub const fn new(record_id: String, name: String, look: LookResource) -> Self {
        Self {
            record_id,
            name,
            look,
            archived_at: None,
        }
    }

    /// The same, archived since `archived_at`.
    #[must_use]
    pub fn archived_since(mut self, archived_at: Option<Timestamp>) -> Self {
        self.archived_at = archived_at;
        self
    }
}
