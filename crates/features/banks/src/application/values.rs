//! What a use case is asked with.

use muninn_core::event_store::StreamVersion;
use muninn_core::ids::{CorrelationId, UserId};

use crate::domain::{BankId, BankKey};

/// The acting person and the request they make.
#[derive(Debug, Clone, Copy)]
pub struct Asking {
    owner: UserId,
    correlation: CorrelationId,
}

impl Asking {
    /// The request `correlation` of `owner`.
    #[must_use]
    pub const fn new(owner: UserId, correlation: CorrelationId) -> Self {
        Self { owner, correlation }
    }

    /// The person.
    #[must_use]
    pub const fn owner(&self) -> UserId {
        self.owner
    }

    /// The request.
    #[must_use]
    pub const fn correlation(&self) -> CorrelationId {
        self.correlation
    }
}

/// A request about one bank of the person asking.
#[derive(Debug, Clone, Copy)]
pub struct Request {
    asking: Asking,
    bank_id: BankId,
}

impl Request {
    /// `asking` about the bank `bank_id`.
    #[must_use]
    pub const fn new(asking: Asking, bank_id: BankId) -> Self {
        Self { asking, bank_id }
    }

    /// Who asks.
    #[must_use]
    pub const fn asking(&self) -> Asking {
        self.asking
    }

    /// Which bank, of whom.
    #[must_use]
    pub const fn key(&self) -> BankKey {
        BankKey::new(self.asking.owner(), self.bank_id)
    }
}

/// A change to a bank the person saw at a version.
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
