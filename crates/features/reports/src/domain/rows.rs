//! The rows of a month view: an account with its balances and the entries by tag.

use std::cmp::Reverse;

use muninn_core::money::{Currency, Money, MoneyError};

use super::{Account, AccountFacts, Month, MonthFacts, Standing, Tag, TagFacts, Totals};

/// The balances around a month. Either is none when its day is before the opening date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Balances {
    start: Option<Money>,
    end: Option<Money>,
}

impl Balances {
    fn around(facts: &AccountFacts, month: Month) -> Result<Self, MoneyError> {
        let (opening, counted) = (facts.account().opening(), facts.counted());
        let carried = opening.balance().checked_add(counted.before())?;
        let closing = carried.checked_add(counted.within())?;
        Ok(Self {
            start: (opening.date() <= month.first()).then_some(carried),
            end: (opening.date() <= month.last()).then_some(closing),
        })
    }

    /// Before the first day of the month.
    #[must_use]
    pub const fn start(&self) -> Option<Money> {
        self.start
    }

    /// After its last day.
    #[must_use]
    pub const fn end(&self) -> Option<Money> {
        self.end
    }
}

/// An account as the view lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountRow {
    account: Account,
    totals: Totals,
    balances: Balances,
}

impl AccountRow {
    /// The row of `facts`, or none when the view leaves the account out: one without entries in
    /// the month shows once it is open, and no longer when archived and empty.
    pub(super) fn listed(facts: &AccountFacts, month: Month) -> Result<Option<Self>, MoneyError> {
        let account = facts.account();
        let balances = Balances::around(facts, month)?;
        let archived = matches!(account.label().standing(), Standing::Archived(_));
        let held = balances
            .end
            .is_some_and(|end| !archived || end.minor_units() != 0);
        let totals = facts.activity();
        let shown = totals.is_some() || held;
        Ok(shown.then(|| Self {
            account: account.clone(),
            totals: totals.unwrap_or_else(|| Totals::zero(account.currency())),
            balances,
        }))
    }

    /// The account.
    #[must_use]
    pub const fn account(&self) -> &Account {
        &self.account
    }

    /// What its entries of the month add up to.
    #[must_use]
    pub const fn totals(&self) -> Totals {
        self.totals
    }

    /// Its balances.
    #[must_use]
    pub const fn balances(&self) -> Balances {
        self.balances
    }
}

/// The entries of a month with one tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagRow {
    tag: Tag,
    totals: Totals,
}

impl TagRow {
    /// The tag.
    #[must_use]
    pub const fn tag(&self) -> &Tag {
        &self.tag
    }

    /// What they add up to.
    #[must_use]
    pub const fn totals(&self) -> Totals {
        self.totals
    }
}

/// Whether some entry counts in more than one tag, so that the tags add up to more than the month.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Overlap {
    /// No entry does.
    Disjoint,
    /// One does.
    Shared,
}

/// The tagged rows, newest tag first.
#[derive(Debug, Clone, PartialEq, Eq)]
struct TagRows(Vec<TagRow>);

/// A currency's month by tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ByTag {
    tags: TagRows,
    untagged: Totals,
    overlap: Overlap,
}

impl ByTag {
    pub(super) fn from_facts(facts: &MonthFacts, currency: Currency) -> Result<Self, MoneyError> {
        let held = facts.tags().iter();
        let held = held.filter(|found| found.totals().currency() == currency);
        let mut tags: Vec<TagRow> = held.clone().filter_map(tagged).collect();
        tags.sort_by_key(|row| Reverse(row.tag.tag_id()));
        let untagged = held.filter(|found| found.tag().is_none());
        let untagged = added(currency, untagged.map(TagFacts::totals))?;
        Ok(Self {
            tags: TagRows(tags),
            untagged,
            overlap: overlap(facts, currency),
        })
    }

    /// The tags with entries, newest first.
    #[must_use]
    pub fn tags(&self) -> &[TagRow] {
        &self.tags.0
    }

    /// The entries without a tag.
    #[must_use]
    pub const fn untagged(&self) -> Totals {
        self.untagged
    }

    /// Whether the tags overlap.
    #[must_use]
    pub const fn overlap(&self) -> Overlap {
        self.overlap
    }
}

fn overlap(facts: &MonthFacts, currency: Currency) -> Overlap {
    if facts.overlaps().contains(currency) {
        return Overlap::Shared;
    }
    Overlap::Disjoint
}

/// The sum of totals of one currency.
pub(super) fn added(
    currency: Currency,
    totals: impl Iterator<Item = Totals>,
) -> Result<Totals, MoneyError> {
    let mut totals = totals;
    totals.try_fold(Totals::zero(currency), Totals::sum)
}

fn tagged(found: &TagFacts) -> Option<TagRow> {
    let tag = found.tag()?.clone();
    Some(TagRow {
        tag,
        totals: found.totals(),
    })
}
