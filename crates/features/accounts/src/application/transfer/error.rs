//! Why a use case on a transfer refused.

use crate::application::{PortError, WriteError};
use crate::domain::TransferError;

/// Which end of a transfer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The account the money leaves.
    Source,
    /// The one it enters.
    Destination,
}

/// Why something a transfer points at cannot be on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TransferReferenceRefusal {
    /// The person has no such account.
    #[error("there is no such {0:?} account")]
    UnknownAccount(Side),
    /// The account is archived, so no transfer can start using it.
    #[error("the {0:?} account is archived")]
    ArchivedAccount(Side),
    /// The amount is not in the currency of the source account.
    #[error("the value is not in the currency of the accounts")]
    ValueCurrency,
    /// The destination holds another currency than the source.
    #[error("the accounts hold different currencies")]
    AccountCurrencies,
    /// The person has no such tag.
    #[error("there is no such tag")]
    UnknownTag,
    /// The tag is archived, so no transfer can start using it.
    #[error("the tag is archived")]
    ArchivedTag,
}

/// Why a use case on a transfer refused.
#[derive(Debug, thiserror::Error)]
pub enum TransferRefusal {
    /// The person has no such transfer, or no such account to list.
    #[error("there is no such record")]
    Unknown,
    /// The state of the transfer refuses the change.
    #[error(transparent)]
    State(#[from] TransferError),
    /// It points at something it cannot.
    #[error(transparent)]
    Reference(#[from] TransferReferenceRefusal),
    /// The change was not stored.
    #[error(transparent)]
    Write(#[from] WriteError),
    /// The store.
    #[error(transparent)]
    Port(#[from] PortError),
}
