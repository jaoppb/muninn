//! What was refunded of a card purchase and what is left to refund.

use muninn_core::money::Money;

use super::{Refunded, Refunds};
use crate::domain::{Entry, EntryKind, EntryState};

/// The two sums of a card purchase, in its currency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefundBalance {
    refunded: Money,
    refundable: Money,
}

impl RefundBalance {
    /// The sums of `entry` with `refunds`, `None` for one paid from an account, which cannot be
    /// refunded. Nothing is left of a voided one.
    #[must_use]
    pub fn for_entry<K: EntryKind>(entry: &Entry<K>, refunds: &Refunds) -> Option<Self> {
        let posting = entry.details().posting();
        posting.paid_from().card()?;
        let bought = posting.amount().money();
        let sum = refunds.refunded(None).map_or(0, Refunded::minor_units);
        let sum = i64::try_from(sum).unwrap_or(i64::MAX);
        let left = match entry.state() {
            EntryState::Active => bought.minor_units().saturating_sub(sum),
            EntryState::Voided => 0,
        };
        Some(Self {
            refunded: Money::new(sum, bought.currency()),
            refundable: Money::new(left, bought.currency()),
        })
    }

    /// The sum of the refunds that count.
    #[must_use]
    pub const fn refunded(self) -> Money {
        self.refunded
    }

    /// What a refund would be accepted for now.
    #[must_use]
    pub const fn refundable(self) -> Money {
        self.refundable
    }
}
