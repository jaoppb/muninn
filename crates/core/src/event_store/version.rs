//! Positions in a stream, for optimistic concurrency.

use std::num::NonZeroU64;

/// The version of an existing stream: the position of its last event, from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StreamVersion(NonZeroU64);

impl StreamVersion {
    /// The version of a stream with one event.
    pub const FIRST: Self = Self(NonZeroU64::MIN);

    /// The version at this position.
    #[must_use]
    pub const fn new(position: NonZeroU64) -> Self {
        Self(position)
    }

    /// The position.
    #[must_use]
    pub const fn get(self) -> NonZeroU64 {
        self.0
    }

    /// The version `events` events later, or `None` on overflow.
    #[must_use]
    pub fn advanced_by(self, events: u64) -> Option<Self> {
        self.0.checked_add(events).map(Self)
    }
}

/// Where the caller believes the stream is. There is no "any".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpectedVersion {
    /// The stream does not exist yet.
    NoStream,
    /// The stream is at this version.
    Exact(StreamVersion),
}
