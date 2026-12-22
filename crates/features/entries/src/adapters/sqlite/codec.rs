//! The stored JSON of the item events, the same for every kind but for the event type names. One wire struct per released version, never changed.

use muninn_core::event_store::Cause;
use muninn_shared::store::events::{EncodedEvent, RecordedEvent};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::domain::{ItemEvent, Name};

/// The record of a creation and of a rename.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct NamedV1 {
    name: String,
}

fn named(name: &Name) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(&NamedV1 {
        name: name.as_str().to_owned(),
    })
}

fn name_of(json: &[u8]) -> Result<Name, Cause> {
    let record: NamedV1 = serde_json::from_slice(json)?;
    Ok(Name::parse(&record.name)?)
}

/// Archiving records nothing: its record is the empty object.
fn empty(json: &[u8], event: ItemEvent) -> Result<ItemEvent, Cause> {
    let record: Map<String, Value> = serde_json::from_slice(json)?;
    record
        .is_empty()
        .then_some(event)
        .ok_or_else(|| "the event holds no field".into())
}

/// The record of `event`, under the type names `[created, renamed, archived, unarchived]`.
pub(super) fn encode(types: [&'static str; 4], event: &ItemEvent) -> Result<EncodedEvent, Cause> {
    let [created, renamed, archived, unarchived] = types;
    let (event_type, json) = match event {
        ItemEvent::Created(name) => (created, named(name)?),
        ItemEvent::Renamed(name) => (renamed, named(name)?),
        ItemEvent::Archived => (archived, serde_json::to_vec(&Map::new())?),
        ItemEvent::Unarchived => (unarchived, serde_json::to_vec(&Map::new())?),
    };
    Ok(EncodedEvent::new(event_type, 1, json))
}

/// The event of `record`, read with the same type names.
pub(super) fn decode(
    types: [&'static str; 4],
    record: RecordedEvent<'_>,
) -> Result<ItemEvent, Cause> {
    let [created, renamed, archived, unarchived] = types;
    let (json, kind) = (record.json(), record.event_type());
    match record.schema_version() {
        1 if kind == created => name_of(json).map(ItemEvent::Created),
        1 if kind == renamed => name_of(json).map(ItemEvent::Renamed),
        1 if kind == archived => empty(json, ItemEvent::Archived),
        1 if kind == unarchived => empty(json, ItemEvent::Unarchived),
        _ => Err("unknown event".into()),
    }
}
