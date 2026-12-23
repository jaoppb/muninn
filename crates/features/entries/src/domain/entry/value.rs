//! What an entry says.

use std::collections::BTreeSet;
use std::fmt;

use muninn_core::calendar::CalendarDate;
use muninn_core::money::Money;

use super::{AccountId, CounterpartyId, EntryKind};
use crate::domain::TagId;

/// The most characters a note has.
const LONGEST_NOTE: usize = 500;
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

/// Longer than 500 characters or holding a control character other than a line break.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("not a note")]
pub struct InvalidNote;

/// Free text on an entry: trimmed, with `\n` line breaks. It never prints in `Debug`, because it
/// is personal data.
#[derive(Clone, PartialEq, Eq)]
pub struct Note(String);

impl Note {
    /// Tidies `raw`. A blank one is no note.
    ///
    /// # Errors
    ///
    /// [`InvalidNote`].
    pub fn parse(raw: &str) -> Result<Option<Self>, InvalidNote> {
        let text = raw.replace("\r\n", "\n");
        let text = text.trim();
        let controlled = text.chars().any(|one| one.is_control() && one != '\n');
        let fits = text.chars().count() <= LONGEST_NOTE && !controlled;
        fits.then(|| (!text.is_empty()).then(|| Self(text.to_owned())))
            .ok_or(InvalidNote)
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Note {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Note(redacted)")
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

/// What moves a balance: how much, on which day, on which account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Posting {
    amount: Amount,
    date: CalendarDate,
    account: AccountId,
}

impl Posting {
    /// `amount` on `date` on `account`.
    #[must_use]
    pub const fn new(amount: Amount, date: CalendarDate, account: AccountId) -> Self {
        Self {
            amount,
            date,
            account,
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

    /// The account that paid or received.
    #[must_use]
    pub const fn account(&self) -> AccountId {
        self.account
    }
}

/// What explains an entry: who is on the other side, a note and tags.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Description<K: EntryKind> {
    counterparty: CounterpartyId<K>,
    note: Option<Note>,
    tags: TagSet,
}

impl<K: EntryKind> Description<K> {
    /// An entry with `counterparty`, without note or tags.
    #[must_use]
    pub fn new(counterparty: CounterpartyId<K>) -> Self {
        Self {
            counterparty,
            note: None,
            tags: TagSet::default(),
        }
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

    /// The place or source.
    #[must_use]
    pub const fn counterparty(&self) -> CounterpartyId<K> {
        self.counterparty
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

    /// The rest.
    #[must_use]
    pub const fn description(&self) -> &Description<K> {
        &self.description
    }
}
