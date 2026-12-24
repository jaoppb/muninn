//! What a query port knows about one person's month, before the rules are applied.

use std::collections::BTreeSet;

use muninn_core::money::{Currency, Money, MoneyError};

use super::card_facts::CardFacts;
use super::tags::Tags;
use super::{Account, CardTotals, Details, DueCharge, Share, Tag, TagFacts, TagId, Totals};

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

/// The tags of `wanted` as `tags` names them; the untagged key without any.
fn named(tags: &[Tag], wanted: &[TagId]) -> Vec<Option<Tag>> {
    if wanted.is_empty() {
        return vec![None];
    }
    let found = wanted.iter();
    found
        .map(|wanted| tags.iter().find(|tag| tag.tag_id() == *wanted).cloned())
        .collect()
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
    pub fn new(accounts: Vec<AccountFacts>, tags: Vec<TagFacts>, overlaps: Overlaps) -> Self {
        Self {
            accounts: Accounts(accounts),
            tags: Tags::new(tags),
            overlaps,
            cards: CardFacts::empty(),
        }
    }

    /// The same with what was charged on cards.
    #[must_use]
    pub fn with_cards(mut self, cards: CardTotals) -> Self {
        self.cards.set_bought(cards);
        self
    }

    /// The same with the card charges due in the month.
    #[must_use]
    pub fn with_due(mut self, due: Vec<DueCharge>) -> Self {
        self.cards.set_due(due);
        self
    }

    /// The same with its entries, cards and tags.
    #[must_use]
    pub fn with_details(mut self, details: Details) -> Self {
        self.cards.set_details(details);
        self
    }

    /// Its entries, cards and tags.
    #[must_use]
    pub const fn details(&self) -> &Details {
        self.cards.details()
    }

    /// The same with `charged` counted as an expense in its currency and tags.
    ///
    /// # Errors
    ///
    /// [`MoneyError`] when a sum is out of range.
    pub fn charging(mut self, charged: &Share) -> Result<Self, MoneyError> {
        let signed = charged.amount().checked_neg()?;
        self.cards.buy(signed)?;
        let keys = named(self.cards.details().tags(), charged.tags());
        keys.into_iter()
            .try_for_each(|tag| self.tags.add(tag, signed))?;
        Ok(self)
    }

    /// The card charges due in the month.
    #[must_use]
    pub fn due(&self) -> &[DueCharge] {
        self.cards.due()
    }

    /// What was charged on cards.
    #[must_use]
    pub const fn cards(&self) -> &CardTotals {
        self.cards.bought()
    }

    /// Every account.
    #[must_use]
    pub fn accounts(&self) -> &[AccountFacts] {
        &self.accounts.0
    }

    /// The tags with entries, and the untagged entries.
    #[must_use]
    pub fn tags(&self) -> &[TagFacts] {
        self.tags.found()
    }

    /// Where the tag totals overlap.
    #[must_use]
    pub const fn overlaps(&self) -> &Overlaps {
        &self.overlaps
    }
}
