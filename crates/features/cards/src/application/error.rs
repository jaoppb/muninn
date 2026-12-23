//! Why a use case or a port refused.

use muninn_core::event_store::Cause;

use crate::domain::{CardError, LedgerError};

/// A repository that failed.
#[derive(Debug, thiserror::Error)]
pub enum PortError {
    /// Likely to pass: the client may retry.
    #[error("the cards store is busy")]
    Busy(#[source] Cause),
    /// Anything else.
    #[error("the cards store failed")]
    Failed(#[source] Cause),
}

/// Marks a cause as temporary.
#[derive(Debug, Clone, Copy, thiserror::Error)]
#[error("busy")]
pub struct Busy;

/// Why a change was not stored.
#[derive(Debug, thiserror::Error)]
pub enum WriteError {
    /// A new card with an id that is used.
    #[error("a card with this id exists")]
    IdTaken,
    /// Someone else changed the card first.
    #[error("the card changed meanwhile")]
    Stale,
    /// The store.
    #[error(transparent)]
    Port(#[from] PortError),
}

/// Why the account named to pay with cannot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AccountProblem {
    /// The person has no such account.
    #[error("there is no such account")]
    Unknown,
    /// It takes no new movement.
    #[error("the account is archived")]
    Archived,
    /// It holds another currency than the card.
    #[error("the account has another currency")]
    Currency,
}

/// Why a card use case refused.
#[derive(Debug, thiserror::Error)]
pub enum CardRefusal {
    /// The person has no such card.
    #[error("there is no such card")]
    Unknown,
    /// The card refuses the change.
    #[error(transparent)]
    State(#[from] CardError),
    /// The statements refuse the change.
    #[error(transparent)]
    Ledger(#[from] LedgerError),
    /// The account cannot pay.
    #[error(transparent)]
    Account(#[from] AccountProblem),
    /// An amount is not in the card's currency; it names the field.
    #[error("the amount has another currency")]
    Currency(&'static str),
    /// The change was not stored.
    #[error(transparent)]
    Write(#[from] WriteError),
    /// The store.
    #[error(transparent)]
    Port(#[from] PortError),
}
