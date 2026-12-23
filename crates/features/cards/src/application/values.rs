//! What a use case is asked with and answers.

use muninn_core::event_store::StreamVersion;
use muninn_core::ids::CorrelationId;

use crate::domain::CardKey;

/// The acting person, the card they name and the request that asks.
#[derive(Debug, Clone, Copy)]
pub struct Request {
    key: CardKey,
    correlation: CorrelationId,
}

impl Request {
    /// The request `correlation` about `key`, whose owner is the acting user.
    #[must_use]
    pub const fn new(key: CardKey, correlation: CorrelationId) -> Self {
        Self { key, correlation }
    }

    /// Which card, of whom.
    #[must_use]
    pub const fn key(&self) -> CardKey {
        self.key
    }

    /// The request that asks.
    #[must_use]
    pub const fn correlation(&self) -> CorrelationId {
        self.correlation
    }
}

/// A change to a card the person saw at a version.
#[derive(Debug, Clone, Copy)]
pub struct Edit {
    request: Request,
    seen: StreamVersion,
}

impl Edit {
    /// A change to what was seen at `seen`.
    #[must_use]
    pub const fn new(request: Request, seen: StreamVersion) -> Self {
        Self { request, seen }
    }

    /// The request that changes it.
    #[must_use]
    pub const fn request(&self) -> Request {
        self.request
    }

    /// The version the person saw.
    #[must_use]
    pub const fn seen(&self) -> StreamVersion {
        self.seen
    }
}
