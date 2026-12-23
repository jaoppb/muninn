//! A purchase on a card as a statement lists it. The `entries` slice records it.

use muninn_core::calendar::CalendarDate;
use muninn_core::money::Money;
use muninn_core::text::Note;
use muninn_core::typed_id;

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
    date: CalendarDate,
    amount: Money,
    detail: PurchaseDetail,
}

impl Purchase {
    /// The purchase `expense` of `amount` on `date`, once it has its detail.
    #[must_use]
    pub const fn drafted(expense: PurchaseId, date: CalendarDate, amount: Money) -> PurchaseDraft {
        PurchaseDraft {
            expense,
            date,
            amount,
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

    /// What it cost.
    #[must_use]
    pub const fn amount(&self) -> Money {
        self.amount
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
    amount: Money,
}

impl PurchaseDraft {
    /// The purchase with `detail`.
    #[must_use]
    pub const fn with(self, detail: PurchaseDetail) -> Purchase {
        Purchase {
            expense: self.expense,
            date: self.date,
            amount: self.amount,
            detail,
        }
    }
}
