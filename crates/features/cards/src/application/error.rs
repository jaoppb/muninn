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
    /// Something the change relied on, which another slice owns, changed first.
    #[error("what the change relied on changed meanwhile")]
    Moved,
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

/// Why the bank or product named cannot be the card's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum BankProblem {
    /// The person has no such bank.
    #[error("there is no such bank")]
    Unknown,
    /// It takes no new card.
    #[error("the bank is archived")]
    Archived,
    /// The bank does not offer the product.
    #[error("the bank has no such product")]
    Product,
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
    /// The bank or product is refused.
    #[error(transparent)]
    Bank(#[from] BankProblem),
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
