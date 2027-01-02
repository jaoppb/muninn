//! What a use case on an entry is asked with.

use muninn_core::event_store::StreamVersion;
use muninn_core::ids::CorrelationId;

use crate::application::entry::Together;
use crate::domain::{EntryDetails, EntryKey, EntryKind, EntryProfile};

/// The acting person, the entry they name and the request that asks.
#[derive(Debug, Clone, Copy)]
pub struct EntryRequest {
    key: EntryKey,
    correlation: CorrelationId,
}

impl EntryRequest {
    /// The request `correlation` about `key`, whose owner is the acting user.
    #[must_use]
    pub const fn new(key: EntryKey, correlation: CorrelationId) -> Self {
        Self { key, correlation }
    }

    /// The entry and the acting person, its owner.
    #[must_use]
    pub const fn key(&self) -> EntryKey {
        self.key
    }

    /// The request that asks.
    #[must_use]
    pub const fn correlation(&self) -> CorrelationId {
        self.correlation
    }
}

/// A change to an entry the person saw at a version.
#[derive(Debug, Clone, Copy)]
pub struct EntryEdit {
    request: EntryRequest,
    seen: StreamVersion,
}

impl EntryEdit {
    /// A change to what was seen at `seen`.
    #[must_use]
    pub const fn new(request: EntryRequest, seen: StreamVersion) -> Self {
        Self { request, seen }
    }

    pub(super) const fn request(&self) -> EntryRequest {
        self.request
    }

    pub(super) const fn seen(&self) -> StreamVersion {
        self.seen
    }
}

/// The values of a new entry and what is written with it, or not at all.
#[derive(Debug)]
pub struct Tied<K: EntryKind> {
    details: EntryDetails<K>,
    with: Together,
}

impl<K: EntryKind> Tied<K> {
    /// `details`, written only together with `with`.
    #[must_use]
    pub const fn new(details: EntryDetails<K>, with: Together) -> Self {
        Self { details, with }
    }

    pub(super) const fn details(&self) -> &EntryDetails<K> {
        &self.details
    }

    pub(super) fn together(self) -> Together {
        self.with
    }
}

/// An entry still at the version the person saw, the request changing it and what is written
/// with the change.
pub(super) struct Current<K: EntryKind> {
    profile: EntryProfile<K>,
    request: EntryRequest,
    with: Together,
}

impl<K: EntryKind> Current<K> {
    pub(super) fn new(profile: EntryProfile<K>, request: EntryRequest) -> Self {
        let with = Together::default();
        Self {
            profile,
            request,
            with,
        }
    }

    /// The same change, written only together with `with`.
    pub(super) fn with(mut self, with: Together) -> Self {
        self.with = with;
        self
    }

    pub(super) const fn profile(&self) -> &EntryProfile<K> {
        &self.profile
    }

    pub(super) const fn request(&self) -> EntryRequest {
        self.request
    }

    pub(super) fn into_profile(self) -> EntryProfile<K> {
        self.profile
    }

    pub(super) fn together(self) -> Together {
        self.with
    }
}
