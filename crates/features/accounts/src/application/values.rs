//! What a use case is asked with and answers.

use muninn_core::event_store::{Guard, StreamVersion};
use muninn_core::ids::{CorrelationId, UserId};
use muninn_core::money::{Currency, Money};

use super::LinkedBank;
use crate::domain::{AccountKey, AccountProfile, AccountState};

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

/// The acting person, the account they name and the request that asks.
#[derive(Debug, Clone, Copy)]
pub struct Request {
    key: AccountKey,
    correlation: CorrelationId,
}

impl Request {
    /// The request `correlation` about `key`, whose owner is the acting user.
    #[must_use]
    pub const fn new(key: AccountKey, correlation: CorrelationId) -> Self {
        Self { key, correlation }
    }

    /// Which account, of whom.
    #[must_use]
    pub const fn key(&self) -> AccountKey {
        self.key
    }

    /// The request that asks.
    #[must_use]
    pub const fn correlation(&self) -> CorrelationId {
        self.correlation
    }

    /// Who asks.
    #[must_use]
    pub const fn asking(&self) -> Asking {
        Asking::new(self.key.owner(), self.correlation)
    }
}

/// A change to an account the person saw at a version.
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

/// An account with its derived balance and its bank.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountBalance {
    profile: AccountProfile,
    balance: Money,
    bank: LinkedBank,
}

impl AccountBalance {
    pub(super) const fn new(profile: AccountProfile, balance: Money, bank: LinkedBank) -> Self {
        Self {
            profile,
            balance,
            bank,
        }
    }

    /// Where it is held.
    #[must_use]
    pub const fn bank(&self) -> &LinkedBank {
        &self.bank
    }

    /// The account.
    #[must_use]
    pub const fn profile(&self) -> &AccountProfile {
        &self.profile
    }

    /// The opening balance and every movement since its date.
    #[must_use]
    pub const fn balance(&self) -> Money {
        self.balance
    }
}

/// Whether an account takes new entries, and in which currency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Standing {
    state: AccountState,
    currency: Currency,
    guard: Guard,
}

impl Standing {
    /// An account in `state`, holding `currency`, read from its stream as `guard` saw it.
    #[must_use]
    pub const fn new(state: AccountState, currency: Currency, guard: Guard) -> Self {
        Self {
            state,
            currency,
            guard,
        }
    }

    /// The account's stream as it was when this was read: what relies on this standing is
    /// written only while the stream is still there.
    #[must_use]
    pub const fn guard(&self) -> Guard {
        self.guard
    }

    /// Whether it is open.
    #[must_use]
    pub const fn state(&self) -> AccountState {
        self.state
    }

    /// Its currency.
    #[must_use]
    pub const fn currency(&self) -> Currency {
        self.currency
    }
}
