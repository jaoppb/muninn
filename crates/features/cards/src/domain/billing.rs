//! A refund of a purchase, and what it puts on a statement.

use muninn_core::calendar::CalendarDate;
use muninn_core::money::{InstallmentRefund, Money};
use muninn_core::typed_id;

typed_id! {
    /// The id of a refund, which the `entries` slice records.
    RefundRef
}

/// How much of a refund and what it does to the installments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Taking {
    amount: Money,
    rule: InstallmentRefund,
}

/// A refund of a purchase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refunding {
    refund: RefundRef,
    date: CalendarDate,
    posted: CalendarDate,
    taking: Taking,
}

impl Refunding {
    /// The refund `refund` of `amount` on `date`, on the statement of that day, crediting all of
    /// it until [`Refunding::by`].
    #[must_use]
    pub const fn new(refund: RefundRef, date: CalendarDate, amount: Money) -> Self {
        let taking = Taking {
            amount,
            rule: InstallmentRefund::Credit,
        };
        Self {
            refund,
            date,
            posted: date,
            taking,
        }
    }

    /// The same, placed on the statement of `posted`.
    #[must_use]
    pub const fn posted_on(mut self, posted: CalendarDate) -> Self {
        self.posted = posted;
        self
    }

    /// The same, taken off the installments by `rule`.
    #[must_use]
    pub const fn ruled_by(mut self, rule: InstallmentRefund) -> Self {
        self.taking.rule = rule;
        self
    }

    /// Its id.
    #[must_use]
    pub const fn refund(&self) -> RefundRef {
        self.refund
    }

    /// The day the person says it happened.
    #[must_use]
    pub const fn date(&self) -> CalendarDate {
        self.date
    }

    /// The day that places it on a statement.
    #[must_use]
    pub const fn posted(&self) -> CalendarDate {
        self.posted
    }

    /// What it does to the installments.
    #[must_use]
    pub const fn rule(&self) -> InstallmentRefund {
        self.taking.rule
    }

    /// Its whole amount.
    #[must_use]
    pub const fn amount(&self) -> Money {
        self.taking.amount
    }
}

/// What a refund put on a statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Credited {
    refunding: Refunding,
    closing: CalendarDate,
    credit: Money,
}

impl Credited {
    pub(super) const fn new(refunding: Refunding, closing: CalendarDate, credit: Money) -> Self {
        Self {
            refunding,
            closing,
            credit,
        }
    }

    /// The refund.
    #[must_use]
    pub const fn refunding(&self) -> Refunding {
        self.refunding
    }

    /// The closing date of the statement it is on.
    #[must_use]
    pub const fn closing(&self) -> CalendarDate {
        self.closing
    }

    /// What it takes off that statement's total: what did not come off installments.
    #[must_use]
    pub const fn credit(&self) -> Money {
        self.credit
    }
}
