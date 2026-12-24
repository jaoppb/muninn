//! What an entry says.

use std::collections::BTreeSet;

use muninn_core::calendar::CalendarDate;
use muninn_core::money::{InstallmentCount, InstallmentPlan, Money};

use super::{Description, EntryKind, PaidFrom};
use crate::domain::TagId;

/// The most tags an entry has.
const MOST_TAGS: usize = 20;

/// Zero or negative.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("an entry is above zero")]
pub struct InvalidAmount;

/// The value of an entry: money above zero. The kind says which way it goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Amount(Money);

impl Amount {
    /// `money`, if it is above zero.
    ///
    /// # Errors
    ///
    /// [`InvalidAmount`].
    pub fn new(money: Money) -> Result<Self, InvalidAmount> {
        (money.minor_units() > 0)
            .then_some(Self(money))
            .ok_or(InvalidAmount)
    }

    /// The money.
    #[must_use]
    pub const fn money(self) -> Money {
        self.0
    }
}

/// More than 20 tags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("too many tags")]
pub struct TooManyTags;

/// The tags of an entry, each once.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TagSet(BTreeSet<TagId>);

impl TagSet {
    /// The set of `tags`. A repeated one counts once.
    ///
    /// # Errors
    ///
    /// [`TooManyTags`].
    pub fn new(tags: impl IntoIterator<Item = TagId>) -> Result<Self, TooManyTags> {
        let set: BTreeSet<TagId> = tags.into_iter().collect();
        (set.len() <= MOST_TAGS)
            .then_some(Self(set))
            .ok_or(TooManyTags)
    }

    /// The tags, oldest first.
    pub fn iter(&self) -> impl Iterator<Item = TagId> + '_ {
        self.0.iter().copied()
    }

    /// Whether `tag` is one of them.
    #[must_use]
    pub fn contains(&self, tag: TagId) -> bool {
        self.0.contains(&tag)
    }
}

/// Values that cannot go together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Inconsistency {
    /// A card purchase with a payment method.
    #[error("a card purchase has no payment method")]
    Method,
    /// Installments on an account.
    #[error("only a card purchase is in installments")]
    Installments,
}

/// What moves money: how much, on which day, from what, in how many installments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Posting {
    amount: Amount,
    date: CalendarDate,
    source: PaidFrom,
    plan: InstallmentPlan,
}

impl Posting {
    /// `amount` on `date` from `source`, an account or a card.
    #[must_use]
    pub fn new(amount: Amount, date: CalendarDate, source: impl Into<PaidFrom>) -> Self {
        Self {
            amount,
            date,
            source: source.into(),
            plan: InstallmentPlan::default(),
        }
    }

    /// The same, charged as `plan`.
    #[must_use]
    pub const fn in_installments(mut self, plan: InstallmentPlan) -> Self {
        self.plan = plan;
        self
    }

    /// The installments, one for anything but a card purchase in several.
    #[must_use]
    pub const fn plan(&self) -> InstallmentPlan {
        self.plan
    }

    /// Whether every installment has at least a minor unit.
    #[must_use]
    pub fn installments_fit(&self) -> bool {
        self.plan.fits(self.amount.money())
    }

    /// This purchase once only its first `kept` installments stay, `None` when that cancels
    /// nothing.
    #[must_use]
    pub fn cancelled_after(&self, kept: InstallmentCount) -> Option<Self> {
        let left = self.plan.cut_after(self.amount.money(), kept)?;
        let (amount, plan) = (Amount::new(left.billed()).ok()?, left.plan());
        Some(Self {
            amount,
            plan,
            ..*self
        })
    }

    /// How much.
    #[must_use]
    pub const fn amount(&self) -> Amount {
        self.amount
    }

    /// When.
    #[must_use]
    pub const fn date(&self) -> CalendarDate {
        self.date
    }

    /// The account or card.
    #[must_use]
    pub const fn paid_from(&self) -> PaidFrom {
        self.source
    }
}

/// `old` when it has cancelled installments and `asked` is what it charges, else `asked`.
fn restated(asked: Posting, old: Posting) -> Posting {
    let cancelled = old.plan.cancelled_after().is_some();
    let money = asked.amount == old.amount && asked.date == old.date;
    let held = asked.source == old.source && asked.plan.count() == old.plan.count();
    if cancelled && money && held {
        return old;
    }
    asked
}

/// Everything a person says about an entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryDetails<K: EntryKind> {
    posting: Posting,
    description: Description<K>,
}

impl<K: EntryKind> EntryDetails<K> {
    /// `posting`, explained by `description`.
    #[must_use]
    pub const fn new(posting: Posting, description: Description<K>) -> Self {
        Self {
            posting,
            description,
        }
    }

    /// What moves the balance.
    #[must_use]
    pub const fn posting(&self) -> &Posting {
        &self.posting
    }

    /// These, unless a card purchase names a payment method (the card is how it was paid) or
    /// anything else is in installments.
    ///
    /// # Errors
    ///
    /// [`Inconsistency`].
    pub fn consistent(self) -> Result<Self, Inconsistency> {
        let carded = self.posting.paid_from().card().is_some();
        let methodical = self.description.method().is_some();
        let split = self.posting.plan().count() > InstallmentCount::ONE;
        match (carded, methodical, split) {
            (true, true, _) => Err(Inconsistency::Method),
            (false, _, true) => Err(Inconsistency::Installments),
            _ => Ok(self),
        }
    }

    /// These with the cancelled installments of `old`, when they restate what it charges.
    #[must_use]
    pub fn keeping_cancellation(mut self, old: &Self) -> Self {
        self.posting = restated(self.posting, old.posting);
        self
    }

    /// The same entry once only its first `kept` installments stay, `None` when that cancels
    /// nothing.
    #[must_use]
    pub fn cancelled_after(&self, kept: InstallmentCount) -> Option<Self> {
        let posting = self.posting.cancelled_after(kept)?;
        Some(Self {
            posting,
            description: self.description.clone(),
        })
    }

    /// The rest.
    #[must_use]
    pub const fn description(&self) -> &Description<K> {
        &self.description
    }
}
