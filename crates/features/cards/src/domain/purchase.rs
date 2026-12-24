//! A purchase on a card as a statement lists it. The `entries` slice records it.

use muninn_core::calendar::CalendarDate;
use muninn_core::money::{InstallmentCount, InstallmentPlan, Money};
use muninn_core::text::Note;
use muninn_core::typed_id;

use super::CycleHistory;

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

/// What it costs and in how many installments it is billed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Charge {
    amount: Money,
    plan: InstallmentPlan,
}

/// One purchase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Purchase {
    expense: PurchaseId,
    date: CalendarDate,
    charge: Charge,
    detail: PurchaseDetail,
}

impl Purchase {
    /// The purchase `expense` of `amount` on `date`, paid at once, once it has its detail.
    #[must_use]
    pub fn drafted(expense: PurchaseId, date: CalendarDate, amount: Money) -> PurchaseDraft {
        let plan = InstallmentPlan::default();
        PurchaseDraft {
            expense,
            date,
            charge: Charge { amount, plan },
        }
    }

    /// The expense.
    #[must_use]
    pub const fn expense_id(&self) -> PurchaseId {
        self.expense
    }

    /// Its day.
    #[must_use]
    pub const fn date(&self) -> CalendarDate {
        self.date
    }

    /// What is billed for it.
    #[must_use]
    pub const fn amount(&self) -> Money {
        self.charge.amount
    }

    /// Its installments.
    #[must_use]
    pub const fn plan(&self) -> InstallmentPlan {
        self.charge.plan
    }

    /// Its billed installments, each on the statement after the one before, the first on the
    /// statement of the purchase date.
    pub fn installments(&self, history: &CycleHistory) -> impl Iterator<Item = Installment> {
        let numbers = (1..=self.plan().billed_count().get()).filter_map(InstallmentCount::new);
        let parts = self.plan().parts(self.amount());
        let closings = history.closings_after(self.date);
        let found = numbers.zip(parts).zip(closings);
        found.map(|((number, amount), closing)| Installment {
            closing,
            number,
            amount,
        })
    }

    /// Where and what.
    #[must_use]
    pub const fn detail(&self) -> &PurchaseDetail {
        &self.detail
    }
}

/// A purchase still without its detail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PurchaseDraft {
    expense: PurchaseId,
    date: CalendarDate,
    charge: Charge,
}

impl PurchaseDraft {
    /// The same billed in `plan`.
    #[must_use]
    pub const fn in_installments(mut self, plan: InstallmentPlan) -> Self {
        self.charge.plan = plan;
        self
    }

    /// The purchase with `detail`.
    #[must_use]
    pub const fn with(self, detail: PurchaseDetail) -> Purchase {
        Purchase {
            expense: self.expense,
            date: self.date,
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
