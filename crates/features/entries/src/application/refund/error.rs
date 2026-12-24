//! Why a use case on a refund refused.

use crate::application::{PortError, WriteError};
use crate::domain::RefundError;

/// Why a use case on a refund refused.
#[derive(Debug, thiserror::Error)]
pub enum RefundRefusal {
    /// The person has no such refund.
    #[error("there is no such refund")]
    Unknown,
    /// The person has no such expense.
    #[error("there is no such expense")]
    UnknownExpense,
    /// The expense is voided, so nothing of it can come back.
    #[error("the expense is voided")]
    ExpenseVoided,
    /// The expense was paid from an account.
    #[error("the expense is not a card purchase")]
    NotACardPurchase,
    /// Dated before the purchase.
    #[error("the refund is dated before the purchase")]
    BeforePurchase,
    /// The refunds would come to more than was bought.
    #[error("the refunds exceed the purchase")]
    ExceedsPurchase,
    /// Not in the currency of the purchase.
    #[error("the currency is not that of the purchase")]
    Currency,
    /// The refund is on a closed statement.
    #[error("the card statement is closed")]
    StatementClosed,
    /// The state of the refund refuses the change.
    #[error(transparent)]
    State(#[from] RefundError),
    /// The change was not stored.
    #[error(transparent)]
    Write(#[from] WriteError),
    /// The store.
    #[error(transparent)]
    Port(#[from] PortError),
}
