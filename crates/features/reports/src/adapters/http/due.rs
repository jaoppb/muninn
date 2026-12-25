//! The JSON of the card installments due in a month.

use muninn_core::money::Money;
use muninn_shared::http::{MoneyAmount, RecordRef};
use serde::Serialize;
use utoipa::ToSchema;

use super::wire::{CardRef, card_ref, overlap_flag, record};
use crate::domain::{Card, Due, DueByTag, DueCard, DueTag, Overlap, Tag};

/// What one card charges on statements due in the month.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthCard {
    card: CardRef,
    amount: MoneyAmount,
}

/// What counted in one tag.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthTagAmount {
    tag: RecordRef,
    amount: MoneyAmount,
}

/// The card installments on statements due in the month, those of earlier purchases included,
/// without carried amounts or interest. It is in no other total and moves no balance.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct MonthDue {
    total: MoneyAmount,
    /// Newest card first.
    cards: Vec<MonthCard>,
    #[serde(rename = "byTag")]
    by_tag: MonthDueByTag,
}

/// The same installments by tag.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct MonthDueByTag {
    /// Newest tag first.
    tags: Vec<MonthTagAmount>,
    untagged: MoneyAmount,
    /// Some purchase has several tags and counts in each.
    #[serde(serialize_with = "overlap_flag")]
    #[schema(value_type = bool)]
    overlap: Overlap,
}

impl From<&DueTag> for MonthTagAmount {
    fn from(found: &DueTag) -> Self {
        tag_amount(found.tag(), found.amount())
    }
}

impl From<&DueCard> for MonthCard {
    fn from(found: &DueCard) -> Self {
        card_amount(found.card(), found.amount())
    }
}

pub(super) fn tag_amount(tag: &Tag, amount: Money) -> MonthTagAmount {
    MonthTagAmount {
        tag: record(tag.tag_id().to_string(), tag.label()),
        amount: amount.into(),
    }
}

pub(super) fn card_amount(card: &Card, amount: Money) -> MonthCard {
    MonthCard {
        card: card_ref(card),
        amount: amount.into(),
    }
}

impl From<&DueByTag> for MonthDueByTag {
    fn from(by_tag: &DueByTag) -> Self {
        Self {
            tags: by_tag.tags().iter().map(MonthTagAmount::from).collect(),
            untagged: by_tag.untagged().into(),
            overlap: by_tag.overlap(),
        }
    }
}

impl From<&Due> for MonthDue {
    fn from(due: &Due) -> Self {
        Self {
            total: due.total().into(),
            cards: due.cards().iter().map(MonthCard::from).collect(),
            by_tag: due.by_tag().into(),
        }
    }
}
