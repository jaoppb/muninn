//! What each occurrence of a recurrence registers.

use std::collections::BTreeSet;

use muninn_core::money::Money;
use muninn_core::text::Note;

use super::{Payment, Reference, TagId};

/// The most tags a recurrence has.
const MOST_TAGS: usize = 20;

/// Zero or negative.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("a recurrence is above zero")]
pub struct InvalidAmount;

/// The value of a recurrence: money above zero.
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

/// The tags of a recurrence, each once.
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

/// The fields of the entry each occurrence registers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Terms {
    value: Amount,
    payment: Payment,
    note: Option<Note>,
    tags: TagSet,
}

impl Terms {
    /// `value` paid or received as `payment` says, without note or tags.
    #[must_use]
    pub fn new(value: Amount, payment: Payment) -> Self {
        Self {
            value,
            payment,
            note: None,
            tags: TagSet::default(),
        }
    }

    /// The same with `value` instead of its own.
    #[must_use]
    pub const fn valued(mut self, value: Amount) -> Self {
        self.value = value;
        self
    }

    /// The same with `note`.
    #[must_use]
    pub fn noted(mut self, note: Option<Note>) -> Self {
        self.note = note;
        self
    }

    /// The same with `tags`.
    #[must_use]
    pub fn tagged(mut self, tags: TagSet) -> Self {
        self.tags = tags;
        self
    }

    /// The value.
    #[must_use]
    pub const fn value(&self) -> Amount {
        self.value
    }

    /// Who is on the other side and what the money moves through.
    #[must_use]
    pub const fn payment(&self) -> Payment {
        self.payment
    }

    /// The note.
    #[must_use]
    pub const fn note(&self) -> Option<&Note> {
        self.note.as_ref()
    }

    /// The tags.
    #[must_use]
    pub const fn tags(&self) -> &TagSet {
        &self.tags
    }

    /// Every record it refers to.
    pub fn references(&self) -> impl Iterator<Item = Reference> + '_ {
        let sides = [self.payment.through(), self.payment.counterparty()];
        sides
            .into_iter()
            .chain(self.tags.iter().map(Reference::Tag))
    }
}
