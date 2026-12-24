//! What a query port knows about one person's month, before the rules are applied.

use std::collections::{BTreeMap, BTreeSet};

use muninn_core::money::{Currency, Money, MoneyError};
use muninn_core::typed_id;

use super::{Account, DueCharge, Label, Totals};

typed_id! {
    /// The id of a tag, which the `entries` slice owns.
    TagId
}

/// What moved an account's balance: entries dated on or after its opening date only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counted {
    before: Money,
    within: Money,
}

impl Counted {
    /// `before` the first day of the month and `within` it.
    #[must_use]
    pub const fn new(before: Money, within: Money) -> Self {
        Self { before, within }
    }

    /// The net before the month.
    #[must_use]
    pub const fn before(&self) -> Money {
        self.before
    }

    /// The net of the month.
    #[must_use]
    pub const fn within(&self) -> Money {
        self.within
    }
}

/// One account in one month.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountFacts {
    account: Account,
    activity: Option<Totals>,
    counted: Counted,
}

impl AccountFacts {
    /// `account`, with the totals of its entries dated in the month, none without entries.
    #[must_use]
    pub const fn new(account: Account, activity: Option<Totals>, counted: Counted) -> Self {
        Self {
            account,
            activity,
            counted,
        }
    }

    /// The account.
    #[must_use]
    pub const fn account(&self) -> &Account {
        &self.account
    }

    /// The totals of the entries of the month, if there are any.
    #[must_use]
    pub const fn activity(&self) -> Option<Totals> {
        self.activity
    }

    /// What moved its balance.
    #[must_use]
    pub const fn counted(&self) -> Counted {
        self.counted
    }
}

/// A tag with its current name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag {
    tag_id: TagId,
    label: Label,
}

impl Tag {
    /// The tag `tag_id`.
    #[must_use]
    pub const fn new(tag_id: TagId, label: Label) -> Self {
        Self { tag_id, label }
    }

    /// Its id.
    #[must_use]
    pub const fn tag_id(&self) -> TagId {
        self.tag_id
    }

    /// Its name and whether it is archived.
    #[must_use]
    pub const fn label(&self) -> &Label {
        &self.label
    }
}

/// The month's entries of one currency with one tag, or with none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagFacts {
    tag: Option<Tag>,
    totals: Totals,
}

impl TagFacts {
    /// `totals` of the entries with `tag`.
    #[must_use]
    pub const fn new(tag: Option<Tag>, totals: Totals) -> Self {
        Self { tag, totals }
    }

    /// The tag, none for the untagged entries.
    #[must_use]
    pub const fn tag(&self) -> Option<&Tag> {
        self.tag.as_ref()
    }

    /// What they add up to.
    #[must_use]
    pub const fn totals(&self) -> Totals {
        self.totals
    }
}

/// The currencies in which some entry of the month has more than one tag.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Overlaps(BTreeSet<Currency>);

impl Overlaps {
    /// Whether `currency` is one of them.
    #[must_use]
    pub fn contains(&self, currency: Currency) -> bool {
        self.0.contains(&currency)
    }
}

impl FromIterator<Currency> for Overlaps {
    fn from_iter<T: IntoIterator<Item = Currency>>(currencies: T) -> Self {
        Self(currencies.into_iter().collect())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Accounts(Vec<AccountFacts>);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Tags(Vec<TagFacts>);

/// What a month knows of the cards: what was bought in it and what is due in it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct CardFacts {
    bought: CardTotals,
    due: DueCharges,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct DueCharges(Vec<DueCharge>);

/// What the purchases on cards of a month add up to, per currency. No account holds them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CardTotals(BTreeMap<Currency, Totals>);

impl CardTotals {
    /// Adds one purchase: `signed` is below zero.
    ///
    /// # Errors
    ///
    /// [`MoneyError`] when a sum is out of range.
    pub fn add(&mut self, signed: Money) -> Result<(), MoneyError> {
        let currency = signed.currency();
        let sum = self
            .0
            .entry(currency)
            .or_insert_with(|| Totals::zero(currency));
        *sum = sum.moved(signed)?;
        Ok(())
    }

    /// The totals of `currency`, none without purchases.
    #[must_use]
    pub fn in_currency(&self, currency: Currency) -> Option<Totals> {
        self.0.get(&currency).copied()
    }

    /// The currencies with purchases.
    pub fn currencies(&self) -> impl Iterator<Item = Currency> + '_ {
        self.0.keys().copied()
    }
}

/// A person's accounts and tags in one month.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MonthFacts {
    accounts: Accounts,
    tags: Tags,
    overlaps: Overlaps,
    cards: CardFacts,
}

impl MonthFacts {
    /// Every account, listed or not, and every tag with entries.
    #[must_use]
    pub const fn new(accounts: Vec<AccountFacts>, tags: Vec<TagFacts>, overlaps: Overlaps) -> Self {
        Self {
            accounts: Accounts(accounts),
            tags: Tags(tags),
            overlaps,
            cards: CardFacts {
                bought: CardTotals(BTreeMap::new()),
                due: DueCharges(Vec::new()),
            },
        }
    }

    /// The same with what was charged on cards.
    #[must_use]
    pub fn with_cards(mut self, cards: CardTotals) -> Self {
        self.cards.bought = cards;
        self
    }

    /// The same with the card charges due in the month.
    #[must_use]
    pub fn with_due(mut self, due: Vec<DueCharge>) -> Self {
        self.cards.due = DueCharges(due);
        self
    }

    /// The card charges due in the month.
    #[must_use]
    pub fn due(&self) -> &[DueCharge] {
        &self.cards.due.0
    }

    /// What was charged on cards.
    #[must_use]
    pub const fn cards(&self) -> &CardTotals {
        &self.cards.bought
    }

    /// Every account.
    #[must_use]
    pub fn accounts(&self) -> &[AccountFacts] {
        &self.accounts.0
    }

    /// The tags with entries, and the untagged entries.
    #[must_use]
    pub fn tags(&self) -> &[TagFacts] {
        &self.tags.0
    }

    /// Where the tag totals overlap.
    #[must_use]
    pub const fn overlaps(&self) -> &Overlaps {
        &self.overlaps
    }
}
