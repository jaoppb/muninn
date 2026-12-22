//! The stored JSON of the tag events. One wire struct per released version, never changed.

use muninn_core::event_store::Cause;
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::domain::{Name, TagEvent};

pub(super) const CREATED: &str = "entries.TagCreated";
pub(super) const RENAMED: &str = "entries.TagRenamed";
pub(super) const ARCHIVED: &str = "entries.TagArchived";
pub(super) const UNARCHIVED: &str = "entries.TagUnarchived";

/// The record of a creation and of a rename.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TagNamedV1 {
    name: String,
}

fn named(name: &Name) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(&TagNamedV1 {
        name: name.as_str().to_owned(),
    })
}

fn name_of(json: &[u8]) -> Result<Name, Cause> {
    let record: TagNamedV1 = serde_json::from_slice(json)?;
    Ok(Name::parse(&record.name)?)
}

/// Archiving records nothing: its record is the empty object.
fn empty(json: &[u8], event: TagEvent) -> Result<TagEvent, Cause> {
    let record: Map<String, Value> = serde_json::from_slice(json)?;
    record
        .is_empty()
        .then_some(event)
        .ok_or_else(|| "the event holds no field".into())
}

/// The codec of [`TagEvent`].
#[derive(Debug, Clone, Copy, Default)]
pub struct TagCodec;

impl EventCodec<TagEvent> for TagCodec {
    fn encode(&self, event: &TagEvent) -> Result<EncodedEvent, Cause> {
        let (event_type, json) = match event {
            TagEvent::Created(name) => (CREATED, named(name)?),
            TagEvent::Renamed(name) => (RENAMED, named(name)?),
            TagEvent::Archived => (ARCHIVED, serde_json::to_vec(&Map::new())?),
            TagEvent::Unarchived => (UNARCHIVED, serde_json::to_vec(&Map::new())?),
        };
        Ok(EncodedEvent::new(event_type, 1, json))
    }

    fn decode(&self, record: RecordedEvent<'_>) -> Result<TagEvent, Cause> {
        let json = record.json();
        match (record.event_type(), record.schema_version()) {
            (CREATED, 1) => name_of(json).map(TagEvent::Created),
            (RENAMED, 1) => name_of(json).map(TagEvent::Renamed),
            (ARCHIVED, 1) => empty(json, TagEvent::Archived),
            (UNARCHIVED, 1) => empty(json, TagEvent::Unarchived),
            _ => Err("unknown tag event".into()),
        }
    }
}
