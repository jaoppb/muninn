//! The stored JSON of the expense events.

use muninn_core::event_store::Cause;
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::plan::PostingV4;
use super::{
    MethodV2, PostingV1, PostingV3, Record, decode, described, encode, known, parsed, tag_ids,
};
use crate::domain::{Description, EntryDetails, EntryEvent, ExpenseKind};

/// What explains an expense, as stored.
#[derive(Serialize, Deserialize)]
struct DescriptionV1 {
    place_id: String,
    note: Option<String>,
    tag_ids: Vec<String>,
}

/// The record of a registration and of an amendment of an expense: the two above, flat.
/// `unknown` stands in for `deny_unknown_fields`, which does not work with `flatten`.
#[derive(Serialize, Deserialize)]
struct ExpenseV1 {
    #[serde(flatten)]
    posting: PostingV1,
    #[serde(flatten)]
    description: DescriptionV1,
    #[serde(flatten)]
    unknown: Map<String, Value>,
}

/// Version 2: version 1 and the method, `null` for an entry recorded before methods.
#[derive(Serialize, Deserialize)]
struct ExpenseV2 {
    #[serde(flatten)]
    posting: PostingV1,
    #[serde(flatten)]
    description: DescriptionV1,
    method: Option<MethodV2>,
    #[serde(flatten)]
    unknown: Map<String, Value>,
}

/// Version 3: what paid, an account or a card, replaces the account.
#[derive(Deserialize)]
struct ExpenseV3 {
    #[serde(flatten)]
    posting: PostingV3,
    #[serde(flatten)]
    description: DescriptionV1,
    method: Option<MethodV2>,
    #[serde(flatten)]
    unknown: Map<String, Value>,
}

/// Version 4: a card purchase says its installments and what a cancellation left of them.
#[derive(Serialize, Deserialize)]
struct ExpenseV4 {
    #[serde(flatten)]
    posting: PostingV4,
    #[serde(flatten)]
    description: DescriptionV1,
    method: Option<MethodV2>,
    #[serde(flatten)]
    unknown: Map<String, Value>,
}

impl From<ExpenseV3> for ExpenseV4 {
    fn from(old: ExpenseV3) -> Self {
        Self {
            posting: old.posting.into(),
            description: old.description,
            method: old.method,
            unknown: old.unknown,
        }
    }
}

impl From<ExpenseV2> for ExpenseV3 {
    fn from(old: ExpenseV2) -> Self {
        Self {
            posting: old.posting.into(),
            description: old.description,
            method: old.method,
            unknown: old.unknown,
        }
    }
}

impl From<ExpenseV1> for ExpenseV2 {
    fn from(old: ExpenseV1) -> Self {
        Self {
            posting: old.posting,
            description: old.description,
            method: None,
            unknown: old.unknown,
        }
    }
}

impl From<&Description<ExpenseKind>> for DescriptionV1 {
    fn from(description: &Description<ExpenseKind>) -> Self {
        Self {
            place_id: description.counterparty().to_string(),
            note: description.note().map(|note| note.as_str().to_owned()),
            tag_ids: tag_ids(description),
        }
    }
}

impl From<&EntryDetails<ExpenseKind>> for ExpenseV4 {
    fn from(details: &EntryDetails<ExpenseKind>) -> Self {
        Self {
            posting: details.posting().into(),
            description: details.description().into(),
            method: details.description().method().and_then(MethodV2::stored),
            unknown: Map::new(),
        }
    }
}

impl TryFrom<ExpenseV4> for EntryDetails<ExpenseKind> {
    type Error = Cause;

    fn try_from(record: ExpenseV4) -> Result<Self, Cause> {
        known(&record.unknown)?;
        let posting = record.posting.try_into()?;
        let said = record.description;
        let method = record.method.map(TryInto::try_into).transpose()?;
        let description = described(&said.place_id, said.note, &said.tag_ids)?.paid_with(method)?;
        Ok(Self::new(posting, description).consistent()?)
    }
}

impl Record<ExpenseKind> for ExpenseV4 {
    const VERSION: u32 = 4;

    fn read(version: u32, json: &[u8]) -> Result<Self, Cause> {
        match version {
            1 => parsed::<ExpenseV1>(json).map(|old| ExpenseV3::from(ExpenseV2::from(old)).into()),
            2 => parsed::<ExpenseV2>(json).map(|old| ExpenseV3::from(old).into()),
            3 => parsed::<ExpenseV3>(json).map(Self::from),
            4 => parsed(json),
            _ => Err("unknown event".into()),
        }
    }
}

/// The codec of the expense events.
#[derive(Debug, Clone, Copy, Default)]
pub struct ExpenseCodec;

impl EventCodec<EntryEvent<ExpenseKind>> for ExpenseCodec {
    fn encode(&self, event: &EntryEvent<ExpenseKind>) -> Result<EncodedEvent, Cause> {
        encode::<_, ExpenseV4>(event)
    }

    fn decode(&self, record: RecordedEvent<'_>) -> Result<EntryEvent<ExpenseKind>, Cause> {
        decode::<_, ExpenseV4>(record)
    }
}
