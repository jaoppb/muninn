//! The JSON of the card installments due in a month.

use muninn_shared::http::MoneyAmount;
use serde::Serialize;
use utoipa::ToSchema;

use super::wire::{MonthLabel, bank_label, label, overlap_flag};
use crate::domain::{Due, DueByTag, DueCard, DueTag, Overlap};

/// What one card charges on statements due in the month.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthDueCard {
    #[serde(flatten)]
    label: MonthLabel,
    bank: MonthLabel,
    amount: MoneyAmount,
}

/// What the purchases with one tag charge on statements due in the month.
#[derive(Serialize, ToSchema)]
pub(super) struct MonthDueTag {
    #[serde(flatten)]
    label: MonthLabel,
    amount: MoneyAmount,
}

/// The card installments on statements due in the month, those of earlier purchases included,
/// without carried amounts or interest. It is in no other total and moves no balance.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct MonthDue {
    total: MoneyAmount,
    /// Newest card first.
    cards: Vec<MonthDueCard>,
    #[serde(flatten)]
    by_tag: MonthDueByTag,
}

/// The same installments by tag.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct MonthDueByTag {
    /// Newest tag first.
    tags: Vec<MonthDueTag>,
    untagged: MoneyAmount,
    /// Some purchase has several tags and counts in each.
    #[serde(rename = "tagsOverlap", serialize_with = "overlap_flag")]
    #[schema(value_type = bool)]
    overlap: Overlap,
}

impl From<&DueTag> for MonthDueTag {
    fn from(found: &DueTag) -> Self {
        let tag = found.tag();
        Self {
            label: label(tag.tag_id().to_string(), tag.label()),
            amount: found.amount().into(),
        }
    }
}

impl From<&DueCard> for MonthDueCard {
    fn from(found: &DueCard) -> Self {
        Self {
            label: label(found.card().card_id().to_string(), found.card().label()),
            bank: bank_label(found.card()),
            amount: found.amount().into(),
        }
    }
}

impl From<&DueByTag> for MonthDueByTag {
    fn from(by_tag: &DueByTag) -> Self {
        Self {
            tags: by_tag.tags().iter().map(MonthDueTag::from).collect(),
            untagged: by_tag.untagged().into(),
            overlap: by_tag.overlap(),
        }
    }
}

impl From<&Due> for MonthDue {
    fn from(due: &Due) -> Self {
        Self {
            total: due.total().into(),
            cards: due.cards().iter().map(MonthDueCard::from).collect(),
            by_tag: due.by_tag().into(),
        }
    }
}
