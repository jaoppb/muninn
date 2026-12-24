//! Sums of shares by card, by method and by tag.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use muninn_core::money::{Currency, Money, MoneyError};

use super::{Card, CardId, Charge, Method, Overlap, Share, Tag, TagId};

/// What went to one card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardAmount {
    card: Card,
    amount: Money,
}

impl CardAmount {
    /// The card.
    #[must_use]
    pub const fn card(&self) -> &Card {
        &self.card
    }

    /// How much.
    #[must_use]
    pub const fn amount(&self) -> Money {
        self.amount
    }
}

/// What was paid by one method.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MethodAmount {
    method: Method,
    amount: Money,
}

impl MethodAmount {
    /// `amount` paid by `method`.
    #[must_use]
    pub const fn new(method: Method, amount: Money) -> Self {
        Self { method, amount }
    }

    /// The method.
    #[must_use]
    pub const fn method(&self) -> Method {
        self.method
    }

    /// How much.
    #[must_use]
    pub const fn amount(&self) -> Money {
        self.amount
    }
}

/// What counted in one tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagAmount {
    tag: Tag,
    amount: Money,
}

impl TagAmount {
    /// The tag.
    #[must_use]
    pub const fn tag(&self) -> &Tag {
        &self.tag
    }

    /// How much.
    #[must_use]
    pub const fn amount(&self) -> Money {
        self.amount
    }
}

/// Cards with what went to each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct CardAmounts(Vec<CardAmount>);

impl CardAmounts {
    pub(super) fn rows(&self) -> &[CardAmount] {
        &self.0
    }
}

/// Methods with what was paid by each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct MethodAmounts(Vec<MethodAmount>);

impl MethodAmounts {
    pub(super) fn rows(&self) -> &[MethodAmount] {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TagAmounts(Vec<TagAmount>);

/// Money by tag. A share with several tags counts in each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tagged {
    tags: TagAmounts,
    untagged: Money,
    overlap: Overlap,
}

impl Tagged {
    /// The tags with money, newest first.
    #[must_use]
    pub fn tags(&self) -> &[TagAmount] {
        &self.tags.0
    }

    /// What has no tag.
    #[must_use]
    pub const fn untagged(&self) -> Money {
        self.untagged
    }

    /// Whether the tags add up to more than the whole.
    #[must_use]
    pub const fn overlap(&self) -> Overlap {
        self.overlap
    }
}

fn add<K: Ord>(sums: &mut BTreeMap<K, Money>, key: K, amount: Money) -> Result<(), MoneyError> {
    let zero = Money::new(0, amount.currency());
    let sum = sums.entry(key).or_insert(zero);
    *sum = sum.checked_add(amount)?;
    Ok(())
}

/// Each card of `cards` with what `charges` put on it, the largest first.
pub(super) fn by_card<'charge>(
    cards: &[&Card],
    charges: impl Iterator<Item = &'charge Charge>,
) -> Result<CardAmounts, MoneyError> {
    let mut sums: BTreeMap<CardId, Money> = BTreeMap::new();
    for charge in charges {
        add(&mut sums, charge.card(), charge.share().amount())?;
    }
    let named = |(card_id, amount): (CardId, Money)| {
        let card = cards.iter().find(|card| card.card_id() == card_id)?;
        Some(CardAmount {
            card: (*card).clone(),
            amount,
        })
    };
    let mut rows: Vec<CardAmount> = sums.into_iter().filter_map(named).collect();
    rows.sort_by_key(|row| (Reverse(row.amount.minor_units()), row.card.card_id()));
    Ok(CardAmounts(rows))
}

/// Each method with what was paid by it, the largest first.
pub(super) fn by_method(
    paid: impl Iterator<Item = MethodAmount>,
) -> Result<MethodAmounts, MoneyError> {
    let mut sums: BTreeMap<Method, Money> = BTreeMap::new();
    for found in paid {
        add(&mut sums, found.method, found.amount)?;
    }
    let rows = sums.into_iter();
    let mut rows: Vec<MethodAmount> = rows
        .map(|(method, amount)| MethodAmount::new(method, amount))
        .collect();
    rows.sort_by_key(|row| (Reverse(row.amount.minor_units()), row.method));
    Ok(MethodAmounts(rows))
}

fn keys(share: &Share) -> Vec<Option<TagId>> {
    if share.tags().is_empty() {
        return vec![None];
    }
    share.tags().iter().copied().map(Some).collect()
}

fn sums(shares: &[Share]) -> Result<BTreeMap<Option<TagId>, Money>, MoneyError> {
    let mut found = BTreeMap::new();
    let each = shares.iter();
    let mut each = each.flat_map(|share| keys(share).into_iter().map(|key| (key, share.amount())));
    each.try_for_each(|(key, amount)| add(&mut found, key, amount))?;
    Ok(found)
}

fn row(tags: &[Tag], tag_id: TagId, amount: Money) -> Option<TagAmount> {
    let tag = tags.iter().find(|tag| tag.tag_id() == tag_id)?;
    Some(TagAmount {
        tag: tag.clone(),
        amount,
    })
}

/// `shares` of `currency` by the tags of `tags`.
pub(super) fn by_tag(
    currency: Currency,
    shares: &[Share],
    tags: &[Tag],
) -> Result<Tagged, MoneyError> {
    let mut by_key = sums(shares)?;
    let untagged = by_key
        .remove(&None)
        .unwrap_or_else(|| Money::new(0, currency));
    let kept = by_key
        .into_iter()
        .filter_map(|(tag, amount)| row(tags, tag?, amount));
    let mut rows: Vec<TagAmount> = kept.collect();
    rows.sort_by_key(|row| Reverse(row.tag.tag_id()));
    let several = shares.iter().any(|share| share.tags().len() > 1);
    Ok(Tagged {
        tags: TagAmounts(rows),
        untagged,
        overlap: if several {
            Overlap::Shared
        } else {
            Overlap::Disjoint
        },
    })
}
