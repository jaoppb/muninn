//! What a person asks of the book, and what the book asks of other slices.

use std::fmt;

use muninn_core::event_store::StreamVersion;
use muninn_core::ids::{CorrelationId, UserId};

use super::RecurrenceBookPorts;
use crate::domain::{EntryId, Period, RecurrenceKey};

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

    /// Whose recurrence.
    #[must_use]
    pub const fn key(self) -> RecurrenceKey {
        self.key
    }

    /// The request it is part of.
    #[must_use]
    pub const fn correlation(self) -> CorrelationId {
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

/// A change of one occurrence of a recurrence the person saw at a version.
#[derive(Debug, Clone, Copy)]
pub struct OccurrenceChange {
    change: RecurrenceChange,
    period: Period,
}

impl OccurrenceChange {
    /// `change` on the occurrence of `period`.
    #[must_use]
    pub const fn new(change: RecurrenceChange, period: Period) -> Self {
        Self { change, period }
    }

    pub(super) const fn change(self) -> RecurrenceChange {
        self.change
    }

    pub(super) const fn period(self) -> Period {
        self.period
    }
}

/// An entry of a person about to be voided, in a request.
#[derive(Debug, Clone, Copy)]
pub struct VoidedEntry {
    owner: UserId,
    entry: EntryId,
    correlation: CorrelationId,
}

impl VoidedEntry {
    /// The `entry` of `owner`, voided in the request `correlation`.
    #[must_use]
    pub const fn new(owner: UserId, entry: EntryId, correlation: CorrelationId) -> Self {
        Self {
            owner,
            entry,
            correlation,
        }
    }

    pub(super) const fn owner(self) -> UserId {
        self.owner
    }

    pub(super) const fn entry(self) -> EntryId {
        self.entry
    }

    pub(super) const fn correlation(self) -> CorrelationId {
        self.correlation
    }
}

/// What a book asks of other slices.
pub struct Outside<P: RecurrenceBookPorts> {
    catalog: P::Catalog,
    today: P::Today,
    entries: P::Entries,
}

impl<P: RecurrenceBookPorts> Outside<P> {
    /// The records of `catalog`, the days of `today` and the entries of `entries`.
    #[must_use]
    pub const fn new(catalog: P::Catalog, today: P::Today, entries: P::Entries) -> Self {
        Self {
            catalog,
            today,
            entries,
        }
    }

    pub(super) const fn entries(&self) -> &P::Entries {
        &self.entries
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
