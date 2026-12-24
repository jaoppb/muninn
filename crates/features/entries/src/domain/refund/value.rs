//! What a refund says.

use muninn_core::calendar::CalendarDate;
use muninn_core::money::InstallmentRefund;
use muninn_core::text::Note;
use muninn_core::typed_id;

use crate::domain::{Amount, CardId, EntryState};

typed_id! {
    /// The id of a refund.
    RefundId
}

/// What it does to the installments, and what was said about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefundTerms {
    rule: InstallmentRefund,
    note: Option<Note>,
}

impl RefundTerms {
    /// Refunding by `rule`, with `note`.
    #[must_use]
    pub const fn new(rule: InstallmentRefund, note: Option<Note>) -> Self {
        Self { rule, note }
    }

    /// What it does to installments that are not on closed statements.
    #[must_use]
    pub const fn rule(&self) -> InstallmentRefund {
        self.rule
    }

    /// The note.
    #[must_use]
    pub const fn note(&self) -> Option<&Note> {
        self.note.as_ref()
    }
}

/// How much came back, when, and on which day it reached the card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefundDetails {
    amount: Amount,
    date: CalendarDate,
    posted: CalendarDate,
    terms: RefundTerms,
}

impl RefundDetails {
    /// `amount` on `date`, which is also the day it is posted until [`RefundDetails::posted_on`].
    #[must_use]
    pub const fn new(amount: Amount, date: CalendarDate, terms: RefundTerms) -> Self {
        Self {
            amount,
            date,
            posted: date,
            terms,
        }
    }

    /// The same, going on the statement that is open on `posted`.
    #[must_use]
    pub const fn posted_on(mut self, posted: CalendarDate) -> Self {
        self.posted = posted;
        self
    }

    /// How much.
    #[must_use]
    pub const fn amount(&self) -> Amount {
        self.amount
    }

    /// The day the person says it happened.
    #[must_use]
    pub const fn date(&self) -> CalendarDate {
        self.date
    }

    /// The day that places it on a statement: its date, or the day it was recorded when the
    /// statement of its date had closed by then.
    #[must_use]
    pub const fn posted(&self) -> CalendarDate {
        self.posted
    }

    /// Its rule and note.
    #[must_use]
    pub const fn terms(&self) -> &RefundTerms {
        &self.terms
    }
}

/// A refund as it is registered: its id, the card of its purchase and what it says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registration {
    refund_id: RefundId,
    card: CardId,
    details: RefundDetails,
}

impl Registration {
    /// The refund `refund_id` to `card`.
    #[must_use]
    pub const fn new(refund_id: RefundId, card: CardId, details: RefundDetails) -> Self {
        Self {
            refund_id,
            card,
            details,
        }
    }

    /// Its id.
    #[must_use]
    pub const fn refund_id(&self) -> RefundId {
        self.refund_id
    }

    /// The card it goes to.
    #[must_use]
    pub const fn card(&self) -> CardId {
        self.card
    }

    /// What it says.
    #[must_use]
    pub const fn details(&self) -> &RefundDetails {
        &self.details
    }
}

/// A refund as folded from the events of its purchase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refund {
    registration: Registration,
    state: EntryState,
}

impl Refund {
    /// A refund that was just registered.
    #[must_use]
    pub const fn new(registration: Registration) -> Self {
        Self {
            registration,
            state: EntryState::Active,
        }
    }

    /// Its id, card and last values.
    #[must_use]
    pub const fn registration(&self) -> &Registration {
        &self.registration
    }

    /// Whether it counts.
    #[must_use]
    pub const fn state(&self) -> EntryState {
        self.state
    }

    pub(super) fn restate(&mut self, details: RefundDetails) {
        self.registration.details = details;
    }

    pub(super) const fn void(&mut self) {
        self.state = EntryState::Voided;
    }
}

/// What the refunds that count add up to on a purchase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refunded {
    sum: Sum,
    first: CalendarDate,
}

/// Minor units of the currency of the purchase, wide enough to add without overflow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Sum(i128);

impl Refunded {
    /// `minor_units` refunded, the earliest on `first`.
    #[must_use]
    pub const fn new(minor_units: i128, first: CalendarDate) -> Self {
        let sum = Sum(minor_units);
        Self { sum, first }
    }

    /// The sum, in the currency of the purchase.
    #[must_use]
    pub const fn minor_units(self) -> i128 {
        self.sum.0
    }

    /// The earliest date of them.
    #[must_use]
    pub const fn first(self) -> CalendarDate {
        self.first
    }
}
