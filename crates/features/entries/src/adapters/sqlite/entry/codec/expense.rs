//! The stored JSON of the expense events.

use muninn_core::event_store::Cause;
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::{MethodV2, PostingV1, Record, decode, described, encode, known, tag_ids};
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

impl From<&EntryDetails<ExpenseKind>> for ExpenseV2 {
    fn from(details: &EntryDetails<ExpenseKind>) -> Self {
        Self {
            posting: details.posting().into(),
            description: details.description().into(),
            method: details.description().method().map(MethodV2::from),
            unknown: Map::new(),
        }
    }
}

impl TryFrom<ExpenseV2> for EntryDetails<ExpenseKind> {
    type Error = Cause;

    fn try_from(record: ExpenseV2) -> Result<Self, Cause> {
        known(&record.unknown)?;
        let posting = record.posting.try_into()?;
        let said = record.description;
        let method = record.method.map(TryInto::try_into).transpose()?;
        let description = described(&said.place_id, said.note, &said.tag_ids)?.paid_with(method)?;
        Ok(Self::new(posting, description))
    }
}

impl Record<ExpenseKind> for ExpenseV2 {}

/// The codec of the expense events.
#[derive(Debug, Clone, Copy, Default)]
pub struct ExpenseCodec;

impl EventCodec<EntryEvent<ExpenseKind>> for ExpenseCodec {
    fn encode(&self, event: &EntryEvent<ExpenseKind>) -> Result<EncodedEvent, Cause> {
        encode::<_, ExpenseV2>(event)
    }

    fn decode(&self, record: RecordedEvent<'_>) -> Result<EntryEvent<ExpenseKind>, Cause> {
        decode::<_, ExpenseV1, ExpenseV2>(record)
    }
}
