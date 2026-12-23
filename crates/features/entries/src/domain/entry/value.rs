//! What an entry says.

use std::collections::BTreeSet;

use muninn_core::calendar::CalendarDate;
use muninn_core::money::Money;

use super::{Description, EntryKind, MethodNotAccepted, PaidFrom};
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

/// What moves money: how much, on which day, from what.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Posting {
    amount: Amount,
    date: CalendarDate,
    source: PaidFrom,
}

impl Posting {
    /// `amount` on `date` from `source`, an account or a card.
    #[must_use]
    pub fn new(amount: Amount, date: CalendarDate, source: impl Into<PaidFrom>) -> Self {
        Self {
            amount,
            date,
            source: source.into(),
        }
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

    /// These, unless a card purchase names a payment method: the card is how it was paid.
    ///
    /// # Errors
    ///
    /// [`MethodNotAccepted`].
    pub fn consistent(self) -> Result<Self, MethodNotAccepted> {
        let carded = self.posting.paid_from().card().is_some();
        let both = carded && self.description.method().is_some();
        (!both).then_some(self).ok_or(MethodNotAccepted)
    }

    /// The rest.
    #[must_use]
    pub const fn description(&self) -> &Description<K> {
        &self.description
    }
}
