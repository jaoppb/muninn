//! What a transfer says.

use std::collections::BTreeSet;

use muninn_core::calendar::CalendarDate;
use muninn_core::money::Money;
use muninn_core::text::Note;
use muninn_core::typed_id;

use crate::domain::BankAccountId;

typed_id! {
    /// The id of a transfer.
    TransferId
}

typed_id! {
    /// The id of a tag, which the `entries` slice owns.
    TagId
}

/// The most tags a transfer has.
const MOST_TAGS: usize = 20;

/// Zero or negative.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("a transfer is above zero")]
pub struct InvalidAmount;

/// The value of a transfer: money above zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransferAmount(Money);

impl TransferAmount {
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

/// A transfer from an account to itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("a transfer needs two different accounts")]
pub struct SameAccount;

/// The account money leaves and the one it enters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Route {
    source: BankAccountId,
    destination: BankAccountId,
}

impl Route {
    /// From `source` to `destination`.
    ///
    /// # Errors
    ///
    /// [`SameAccount`] when they are one.
    pub fn new(source: BankAccountId, destination: BankAccountId) -> Result<Self, SameAccount> {
        let route = Self {
            source,
            destination,
        };
        (source != destination).then_some(route).ok_or(SameAccount)
    }

    /// Where the money leaves.
    #[must_use]
    pub const fn source(&self) -> BankAccountId {
        self.source
    }

    /// Where it enters.
    #[must_use]
    pub const fn destination(&self) -> BankAccountId {
        self.destination
    }

    /// Whether `account` is either end.
    #[must_use]
    pub fn touches(&self, account: BankAccountId) -> bool {
        self.source == account || self.destination == account
    }
}

/// What moves the balances: how much, on which day, between which accounts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Movement {
    route: Route,
    amount: TransferAmount,
    date: CalendarDate,
}

impl Movement {
    /// `amount` on `date` along `route`.
    #[must_use]
    pub const fn new(route: Route, amount: TransferAmount, date: CalendarDate) -> Self {
        Self {
            route,
            amount,
            date,
        }
    }

    /// The accounts.
    #[must_use]
    pub const fn route(&self) -> Route {
        self.route
    }

    /// How much.
    #[must_use]
    pub const fn amount(&self) -> TransferAmount {
        self.amount
    }

    /// When.
    #[must_use]
    pub const fn date(&self) -> CalendarDate {
        self.date
    }
}

/// More than 20 tags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("too many tags")]
pub struct TooManyTags;

/// The tags of a transfer, each once.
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

/// What explains a transfer.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Annotation {
    note: Option<Note>,
    tags: TagSet,
}

impl Annotation {
    /// `note` and `tags`.
    #[must_use]
    pub const fn new(note: Option<Note>, tags: TagSet) -> Self {
        Self { note, tags }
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

/// Everything a person says about a transfer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransferDetails {
    movement: Movement,
    annotation: Annotation,
}

impl TransferDetails {
    /// `movement`, explained by `annotation`.
    #[must_use]
    pub const fn new(movement: Movement, annotation: Annotation) -> Self {
        Self {
            movement,
            annotation,
        }
    }

    /// What moves the balances.
    #[must_use]
    pub const fn movement(&self) -> &Movement {
        &self.movement
    }

    /// The rest.
    #[must_use]
    pub const fn annotation(&self) -> &Annotation {
        &self.annotation
    }
}
