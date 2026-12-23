//! The stored JSON of the income events.

use muninn_core::event_store::Cause;
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::{MethodV2, PostingV1, Record, decode, described, encode, known, parsed, tag_ids};
use crate::domain::{Description, EntryDetails, EntryEvent, IncomeKind};

/// What explains an income, as stored.
#[derive(Serialize, Deserialize)]
struct DescriptionV1 {
    source_id: String,
    note: Option<String>,
    tag_ids: Vec<String>,
}

/// The record of a registration and of an amendment of an income: the two above, flat.
/// `unknown` stands in for `deny_unknown_fields`, which does not work with `flatten`.
#[derive(Serialize, Deserialize)]
struct IncomeV1 {
    #[serde(flatten)]
    posting: PostingV1,
    #[serde(flatten)]
    description: DescriptionV1,
    #[serde(flatten)]
    unknown: Map<String, Value>,
}

/// Version 2: version 1 and the method, `null` for an entry recorded before methods.
#[derive(Serialize, Deserialize)]
struct IncomeV2 {
    #[serde(flatten)]
    posting: PostingV1,
    #[serde(flatten)]
    description: DescriptionV1,
    method: Option<MethodV2>,
    #[serde(flatten)]
    unknown: Map<String, Value>,
}

impl From<IncomeV1> for IncomeV2 {
    fn from(old: IncomeV1) -> Self {
        Self {
            posting: old.posting,
            description: old.description,
            method: None,
            unknown: old.unknown,
        }
    }
}

impl From<&Description<IncomeKind>> for DescriptionV1 {
    fn from(description: &Description<IncomeKind>) -> Self {
        Self {
            source_id: description.counterparty().to_string(),
            note: description.note().map(|note| note.as_str().to_owned()),
            tag_ids: tag_ids(description),
        }
    }
}

impl From<&EntryDetails<IncomeKind>> for IncomeV2 {
    fn from(details: &EntryDetails<IncomeKind>) -> Self {
        Self {
            posting: details.posting().into(),
            description: details.description().into(),
            method: details.description().method().map(MethodV2::from),
            unknown: Map::new(),
        }
    }
}

impl TryFrom<IncomeV2> for EntryDetails<IncomeKind> {
    type Error = Cause;

    fn try_from(record: IncomeV2) -> Result<Self, Cause> {
        known(&record.unknown)?;
        let posting = record.posting.try_into()?;
        let said = record.description;
        let method = record.method.map(TryInto::try_into).transpose()?;
        let description =
            described(&said.source_id, said.note, &said.tag_ids)?.paid_with(method)?;
        Ok(Self::new(posting, description))
    }
}

impl Record<IncomeKind> for IncomeV2 {
    const VERSION: u32 = 2;

    fn read(version: u32, json: &[u8]) -> Result<Self, Cause> {
        match version {
            1 => parsed::<IncomeV1>(json).map(Self::from),
            2 => parsed(json),
            _ => Err("unknown event".into()),
        }
    }
}

/// The codec of the income events.
#[derive(Debug, Clone, Copy, Default)]
pub struct IncomeCodec;

impl EventCodec<EntryEvent<IncomeKind>> for IncomeCodec {
    fn encode(&self, event: &EntryEvent<IncomeKind>) -> Result<EncodedEvent, Cause> {
        encode::<_, IncomeV2>(event)
    }

    fn decode(&self, record: RecordedEvent<'_>) -> Result<EntryEvent<IncomeKind>, Cause> {
        decode::<_, IncomeV2>(record)
    }
}
