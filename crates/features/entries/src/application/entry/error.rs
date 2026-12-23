//! Why a use case on an entry refused.

use crate::application::{PortError, WriteError};
use crate::domain::EntryError;

/// Something an entry points at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reference {
    /// The bank account.
    Account,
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
    /// The amount is not in the currency of the account.
    #[error("the currency is not the account's")]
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
    /// The store.
    #[error(transparent)]
    Port(#[from] PortError),
}
