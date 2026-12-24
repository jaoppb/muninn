//! Why a use case on an entry refused.

use crate::application::{PortError, WriteError};
use crate::domain::EntryError;

/// Something an entry points at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reference {
    /// The bank account.
    Account,
    /// The credit card.
    Card,
    /// The place or source.
    Counterparty,
    /// One of the tags.
    Tag,
}

/// Why a reference cannot be on an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ReferenceRefusal {
    /// The person has no such record.
    #[error("there is no such {0:?}")]
    Unknown(Reference),
    /// It is archived, so no entry can start using it.
    #[error("the {0:?} is archived")]
    Archived(Reference),
    /// The amount is not in the currency of the account or card.
    #[error("the currency is not that of what paid")]
    Currency,
}

/// Why a use case on an entry refused.
#[derive(Debug, thiserror::Error)]
pub enum EntryRefusal {
    /// The person has no such entry.
    #[error("there is no such entry")]
    Unknown,
    /// The state of the entry refuses the change.
    #[error(transparent)]
    State(#[from] EntryError),
    /// It points at something it cannot.
    #[error(transparent)]
    Reference(#[from] ReferenceRefusal),
    /// The change was not stored.
    #[error(transparent)]
    Write(#[from] WriteError),
    /// Money already on a closed card statement would move.
    #[error("the card statement is closed")]
    StatementClosed,
    /// The change would leave a refund of the purchase without what it refunds.
    #[error("the purchase has a refund")]
    Refunded,
    /// An installment would be less than a minor unit.
    #[error("an installment would be zero")]
    PartTooSmall,
    /// The store.
    #[error(transparent)]
    Port(#[from] PortError),
}
