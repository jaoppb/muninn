//! What a person asks of the book, and what the book asks of other slices.

use std::fmt;

use muninn_core::event_store::StreamVersion;
use muninn_core::ids::CorrelationId;

use super::RecurrenceBookPorts;
use crate::domain::RecurrenceKey;

/// A person asking something of one of their recurrences.
#[derive(Debug, Clone, Copy)]
pub struct RecurrenceRequest {
    key: RecurrenceKey,
    correlation: CorrelationId,
}

impl RecurrenceRequest {
    /// The owner of `key` asking in the request `correlation`.
    #[must_use]
    pub const fn new(key: RecurrenceKey, correlation: CorrelationId) -> Self {
        Self { key, correlation }
    }

    pub(super) const fn key(self) -> RecurrenceKey {
        self.key
    }

    pub(super) const fn correlation(self) -> CorrelationId {
        self.correlation
    }
}

/// A change of a recurrence the person saw at a version.
#[derive(Debug, Clone, Copy)]
pub struct RecurrenceChange {
    request: RecurrenceRequest,
    seen: StreamVersion,
}

impl RecurrenceChange {
    /// `request` on the recurrence as it was at `seen`.
    #[must_use]
    pub const fn new(request: RecurrenceRequest, seen: StreamVersion) -> Self {
        Self { request, seen }
    }

    pub(super) const fn request(self) -> RecurrenceRequest {
        self.request
    }

    pub(super) const fn seen(self) -> StreamVersion {
        self.seen
    }
}

/// What a book asks of other slices.
pub struct Outside<P: RecurrenceBookPorts> {
    catalog: P::Catalog,
    today: P::Today,
}

impl<P: RecurrenceBookPorts> Outside<P> {
    /// The records of `catalog` and the days of `today`.
    #[must_use]
    pub const fn new(catalog: P::Catalog, today: P::Today) -> Self {
        Self { catalog, today }
    }

    pub(super) const fn catalog(&self) -> &P::Catalog {
        &self.catalog
    }

    pub(super) const fn today(&self) -> &P::Today {
        &self.today
    }
}

impl<P: RecurrenceBookPorts> fmt::Debug for Outside<P> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Outside").finish_non_exhaustive()
    }
}
