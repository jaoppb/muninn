//! What an entry moves, and what its refunds change of it.

use muninn_cards::events::{Billable, RefundRef, Refunding};
use muninn_core::Uuid;
use muninn_core::calendar::CalendarDate;
use muninn_core::money::Money;
use muninn_entries::events::{RefundDetails, RefundEvent, RefundId};

use super::changes::{Carded, Holder};
use crate::domain::{AccountId, TagId};

/// How much an entry is and when.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Value {
    /// Above zero for income, below it for an expense.
    signed: Money,
    date: CalendarDate,
}

/// The values of an entry that a report needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Posted {
    holder: Holder,
    value: Value,
    tags: Vec<TagId>,
    /// The refunds of a card purchase that count.
    refunds: Vec<Refunding>,
}

impl Posted {
    /// `signed` held by `holder` on `date`, without tags or refunds.
    pub(super) const fn new(holder: Holder, signed: Money, date: CalendarDate) -> Self {
        Self {
            holder,
            value: Value { signed, date },
            tags: Vec::new(),
            refunds: Vec::new(),
        }
    }

    pub(super) fn tagged(mut self, tags: Vec<TagId>) -> Self {
        self.tags = tags;
        self
    }

    pub(super) fn refunded(mut self, refunds: Vec<Refunding>) -> Self {
        self.refunds = refunds;
        self
    }

    pub(super) const fn account(&self) -> Option<AccountId> {
        match self.holder {
            Holder::Account(account, _) => Some(account),
            Holder::Card(_) => None,
        }
    }

    pub(super) const fn card(&self) -> Option<Carded> {
        match self.holder {
            Holder::Card(carded) => Some(carded),
            Holder::Account(..) => None,
        }
    }

    pub(super) const fn holder(&self) -> Holder {
        self.holder
    }

    /// What was posted, before refunds.
    pub(super) const fn signed(&self) -> Money {
        self.value.signed
    }

    /// What counts in the month of its date: what was posted less what was refunded.
    pub(super) fn net(&self) -> Money {
        let signed = self.value.signed;
        // A refund has the currency of its purchase and they never come to more than it.
        let mut refunded = self.refunds.iter().map(Refunding::amount);
        let found = refunded.try_fold(signed, Money::checked_add);
        found.unwrap_or(signed)
    }

    pub(super) const fn date(&self) -> CalendarDate {
        self.value.date
    }

    /// The refunds that count.
    pub(super) fn refunds(&self) -> &[Refunding] {
        &self.refunds
    }

    /// Notes what a refund event did to it.
    pub(super) fn take_refund(&mut self, change: RefundChange) {
        let restated = change.refund();
        self.refunds.retain(|found| found.refund() != restated);
        self.refunds.extend(change.values());
    }

    /// What a card purchase bills, none on an account.
    pub(super) fn billable(&self) -> Option<Billable> {
        let plan = self.card()?.plan();
        let signed = self.signed();
        let billed = Money::new(signed.minor_units().saturating_neg(), signed.currency());
        let found = Billable::new(self.date(), billed).in_installments(plan);
        Some(found.refunded(self.refunds.clone()))
    }

    pub(super) fn tags(&self) -> &[TagId] {
        &self.tags
    }
}

/// What a refund event does to its purchase.
#[derive(Debug, Clone, Copy)]
pub(super) enum RefundChange {
    /// The refund now has these values.
    Put(Refunding),
    /// It counts nowhere.
    Void(RefundRef),
}

impl RefundChange {
    /// What the refund now says, nothing once voided.
    const fn values(self) -> Option<Refunding> {
        match self {
            Self::Put(refunding) => Some(refunding),
            Self::Void(_) => None,
        }
    }

    pub(super) const fn refund(self) -> RefundRef {
        match self {
            Self::Put(refunding) => refunding.refund(),
            Self::Void(refund) => refund,
        }
    }
}

fn reference(refund: RefundId) -> RefundRef {
    RefundRef::from(Uuid::from(refund))
}

fn refunding(refund: RefundId, details: &RefundDetails) -> Refunding {
    let amount = details.amount().money();
    let found = Refunding::new(reference(refund), details.date(), amount);
    found
        .posted_on(details.posted())
        .ruled_by(details.terms().rule())
}

pub(super) fn refund_change(event: &RefundEvent) -> RefundChange {
    match event {
        RefundEvent::Registered(registration) => {
            RefundChange::Put(refunding(registration.refund_id(), registration.details()))
        }
        RefundEvent::Amended(refund, details) => RefundChange::Put(refunding(*refund, details)),
        RefundEvent::Voided(refund) => RefundChange::Void(reference(*refund)),
    }
}
