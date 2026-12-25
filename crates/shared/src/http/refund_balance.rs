//! What was refunded of a card purchase, wherever the purchase is answered.

use serde::Serialize;
use utoipa::ToSchema;

use super::MoneyAmount;

/// What was refunded of a card purchase, always of the whole purchase.
#[derive(Debug, Serialize, ToSchema)]
pub struct RefundBalanceResource {
    /// The sum of its refunds that count.
    refunded: MoneyAmount,
    /// What a refund of it would be accepted for now: its value less `refunded`, zero once voided.
    refundable: MoneyAmount,
}

impl RefundBalanceResource {
    /// `refunded` of the purchase, which would still take `refundable`.
    #[must_use]
    pub const fn new(refunded: MoneyAmount, refundable: MoneyAmount) -> Self {
        Self {
            refunded,
            refundable,
        }
    }
}
