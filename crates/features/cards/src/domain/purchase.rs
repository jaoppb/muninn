//! A purchase on a card as a statement lists it. The `entries` slice records it.

use muninn_core::calendar::CalendarDate;
use muninn_core::money::{InstallmentCount, InstallmentPlan, Money, MoneyError};
use muninn_core::text::Note;
use muninn_core::typed_id;

use super::{Billable, Billed, CycleHistory, Refunding};

typed_id! {
    /// The id of the expense.
    PurchaseId
}

typed_id! {
    /// The id of the place it was made at.
    PlaceRef
}

typed_id! {
    /// The id of one of its tags.
    TagRef
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TagRefs(Vec<TagRef>);

/// Where it was made and what was said about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurchaseDetail {
    place: PlaceRef,
    note: Option<Note>,
    tags: TagRefs,
}

impl PurchaseDetail {
    /// At `place`, with `note` and `tags`.
    #[must_use]
    pub const fn new(place: PlaceRef, note: Option<Note>, tags: Vec<TagRef>) -> Self {
        Self {
            place,
            note,
            tags: TagRefs(tags),
        }
    }

    /// Where.
    #[must_use]
    pub const fn place(&self) -> PlaceRef {
        self.place
    }

    /// The note.
    #[must_use]
    pub const fn note(&self) -> Option<&Note> {
        self.note.as_ref()
    }

    /// The tags.
    #[must_use]
    pub fn tags(&self) -> &[TagRef] {
        &self.tags.0
    }
}

/// One purchase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Purchase {
    expense: PurchaseId,
    charge: Billable,
    detail: PurchaseDetail,
}

impl Purchase {
    /// The purchase `expense` of `amount` on `date`, paid at once, once it has its detail.
    #[must_use]
    pub fn drafted(expense: PurchaseId, date: CalendarDate, amount: Money) -> PurchaseDraft {
        let charge = Billable::new(date, amount);
        PurchaseDraft { expense, charge }
    }

    /// The expense.
    #[must_use]
    pub const fn expense_id(&self) -> PurchaseId {
        self.expense
    }

    /// Its day.
    #[must_use]
    pub const fn date(&self) -> CalendarDate {
        self.charge.date()
    }

    /// What is billed for it before refunds.
    #[must_use]
    pub const fn amount(&self) -> Money {
        self.charge.amount()
    }

    /// Its installments.
    #[must_use]
    pub const fn plan(&self) -> InstallmentPlan {
        self.charge.plan()
    }

    /// What its refunds add up to.
    #[must_use]
    pub fn refunded(&self) -> Money {
        self.charge.sum_refunded()
    }

    /// What a refund of it would be accepted for.
    #[must_use]
    pub fn refundable(&self) -> Money {
        self.charge.refundable()
    }

    /// Its installments less its refunds, and what those credit.
    ///
    /// # Errors
    ///
    /// [`MoneyError`] when a refund has another currency.
    pub fn billed(&self, history: &CycleHistory) -> Result<Billed, MoneyError> {
        self.charge.billed(history)
    }

    /// Where and what.
    #[must_use]
    pub const fn detail(&self) -> &PurchaseDetail {
        &self.detail
    }
}

/// A purchase still without its detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PurchaseDraft {
    expense: PurchaseId,
    charge: Billable,
}

impl PurchaseDraft {
    /// The same billed in `plan`.
    #[must_use]
    pub fn in_installments(mut self, plan: InstallmentPlan) -> Self {
        self.charge = self.charge.in_installments(plan);
        self
    }

    /// The same refunded by `refunds`.
    #[must_use]
    pub fn refunded(mut self, refunds: Vec<Refunding>) -> Self {
        self.charge = self.charge.refunded(refunds);
        self
    }

    /// The purchase with `detail`.
    #[must_use]
    pub fn with(self, detail: PurchaseDetail) -> Purchase {
        Purchase {
            expense: self.expense,
            charge: self.charge,
            detail,
        }
    }
}

/// One billed installment of a purchase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Installment {
    closing: CalendarDate,
    number: InstallmentCount,
    amount: Money,
}

impl Installment {
    pub(super) const fn new(
        closing: CalendarDate,
        number: InstallmentCount,
        amount: Money,
    ) -> Self {
        Self {
            closing,
            number,
            amount,
        }
    }

    /// The closing date of the statement it is on.
    #[must_use]
    pub const fn closing(&self) -> CalendarDate {
        self.closing
    }

    /// Which one, from 1.
    #[must_use]
    pub const fn number(&self) -> InstallmentCount {
        self.number
    }

    /// Its amount.
    #[must_use]
    pub const fn amount(&self) -> Money {
        self.amount
    }
}
