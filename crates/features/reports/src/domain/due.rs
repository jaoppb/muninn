//! The card charges on the statements due in a month, a second view of card spending next to the
//! purchases dated in it. It changes no balance and no total.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use muninn_core::money::{Currency, Money, MoneyError};
use muninn_core::typed_id;

use super::{Card, Overlap, Tag, TagId};

typed_id! {
    /// The id of a credit card, which the `cards` slice owns.
    CardId
}

/// One installment due in the month.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueCharge {
    card: Card,
    amount: Money,
    tags: ChargeTags,
}

/// The tags of the purchase an installment is of.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ChargeTags(Vec<Tag>);

impl DueCharge {
    /// `amount`, above zero, on `card`, of a purchase with `tags`.
    #[must_use]
    pub const fn new(card: Card, amount: Money, tags: Vec<Tag>) -> Self {
        let tags = ChargeTags(tags);
        Self { card, amount, tags }
    }

    /// What is due.
    #[must_use]
    pub const fn amount(&self) -> Money {
        self.amount
    }
}

/// What one card charges.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueCard {
    card: Card,
    amount: Money,
}

impl DueCard {
    /// The card.
    #[must_use]
    pub const fn card(&self) -> &Card {
        &self.card
    }

    /// What it charges.
    #[must_use]
    pub const fn amount(&self) -> Money {
        self.amount
    }
}

/// What the purchases with one tag charge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueTag {
    tag: Tag,
    amount: Money,
}

impl DueTag {
    /// The tag.
    #[must_use]
    pub const fn tag(&self) -> &Tag {
        &self.tag
    }

    /// What they charge.
    #[must_use]
    pub const fn amount(&self) -> Money {
        self.amount
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DueCards(Vec<DueCard>);

#[derive(Debug, Clone, PartialEq, Eq)]
struct DueTags(Vec<DueTag>);

/// The charges by tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueByTag {
    tags: DueTags,
    untagged: Money,
    overlap: Overlap,
}

impl DueByTag {
    /// The tags with charges, newest first.
    #[must_use]
    pub fn tags(&self) -> &[DueTag] {
        &self.tags.0
    }

    /// What the purchases without a tag charge.
    #[must_use]
    pub const fn untagged(&self) -> Money {
        self.untagged
    }

    /// Whether a purchase counts in several tags.
    #[must_use]
    pub const fn overlap(&self) -> Overlap {
        self.overlap
    }
}

/// The card charges of one currency due in the month.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Due {
    total: Money,
    cards: DueCards,
    by_tag: DueByTag,
}

fn added<'charge>(
    zero: Money,
    charges: impl Iterator<Item = &'charge DueCharge>,
) -> Result<Money, MoneyError> {
    let mut charges = charges;
    charges.try_fold(zero, |sum, charge| sum.checked_add(charge.amount))
}

fn by_card(zero: Money, charges: &[&DueCharge]) -> Result<Vec<DueCard>, MoneyError> {
    let every = charges.iter();
    let cards: BTreeMap<Reverse<CardId>, &Card> = every
        .map(|charge| (Reverse(charge.card.card_id()), &charge.card))
        .collect();
    let summed = cards.into_values().map(|card| {
        let mine = charges.iter().copied().filter(|found| &found.card == card);
        let amount = added(zero, mine)?;
        let card = card.clone();
        Ok(DueCard { card, amount })
    });
    summed.collect()
}

fn by_tag(zero: Money, charges: &[&DueCharge]) -> Result<DueByTag, MoneyError> {
    let every = charges.iter().flat_map(|charge| charge.tags.0.iter());
    let tags: BTreeMap<Reverse<TagId>, &Tag> =
        every.map(|tag| (Reverse(tag.tag_id()), tag)).collect();
    let summed = tags.into_values().map(|tag| {
        let holds = |found: &&DueCharge| found.tags.0.iter().any(|held| held == tag);
        let amount = added(zero, charges.iter().copied().filter(holds))?;
        let tag = tag.clone();
        Ok(DueTag { tag, amount })
    });
    let untagged = charges
        .iter()
        .copied()
        .filter(|found| found.tags.0.is_empty());
    let shared = charges.iter().any(|found| found.tags.0.len() > 1);
    Ok(DueByTag {
        tags: DueTags(summed.collect::<Result<_, MoneyError>>()?),
        untagged: added(zero, untagged)?,
        overlap: if shared {
            Overlap::Shared
        } else {
            Overlap::Disjoint
        },
    })
}

impl Due {
    /// The charges among `charges` in `currency`.
    ///
    /// # Errors
    ///
    /// [`MoneyError`] when a sum is out of range.
    pub fn summed(currency: Currency, charges: &[DueCharge]) -> Result<Self, MoneyError> {
        let zero = Money::new(0, currency);
        let mine = charges.iter();
        let mine = mine.filter(|found| found.amount.currency() == currency);
        let mine: Vec<&DueCharge> = mine.collect();
        Ok(Self {
            total: added(zero, mine.iter().copied())?,
            cards: DueCards(by_card(zero, &mine)?),
            by_tag: by_tag(zero, &mine)?,
        })
    }

    /// Every charge.
    #[must_use]
    pub const fn total(&self) -> Money {
        self.total
    }

    /// The cards with charges, newest first.
    #[must_use]
    pub fn cards(&self) -> &[DueCard] {
        &self.cards.0
    }

    /// The charges by tag.
    #[must_use]
    pub const fn by_tag(&self) -> &DueByTag {
        &self.by_tag
    }
}
