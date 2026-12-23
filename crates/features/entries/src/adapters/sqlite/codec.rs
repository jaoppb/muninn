//! The stored JSON of the item events, the same for every kind but for the event type names. One
//! wire struct per released version, never changed.

use muninn_core::event_store::Cause;
use muninn_core::icon::Icon;
use muninn_shared::store::events::{EncodedEvent, RecordedEvent};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::brands::brand_of;
use crate::domain::{ItemEvent, Label, Name};

/// The record of a rename, and of a creation before icons.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct NamedV1 {
    name: String,
}

/// The record of a creation.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CreatedV2 {
    name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    icon: Option<String>,
}

/// The record of a change of icon. Nothing in it means no icon.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct IconChangedV1 {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    icon: Option<String>,
}

/// A version 1 creation gets the brand its name answered to.
impl TryFrom<NamedV1> for CreatedV2 {
    type Error = Cause;

    fn try_from(record: NamedV1) -> Result<Self, Cause> {
        let brand = brand_of(&Name::parse(&record.name)?);
        Ok(Self {
            name: record.name,
            icon: brand.map(owned),
        })
    }
}

fn owned(icon: Icon) -> String {
    icon.key().to_owned()
}

fn read(icon: Option<String>) -> Result<Option<Icon>, Cause> {
    Ok(icon.map(|key| Icon::parse(&key)).transpose()?)
}

fn created(record: CreatedV2) -> Result<ItemEvent, Cause> {
    let name = Name::parse(&record.name)?;
    let label = Label::new(name, read(record.icon)?);
    Ok(ItemEvent::Created(label))
}

fn created_v1(json: &[u8]) -> Result<ItemEvent, Cause> {
    let record: NamedV1 = serde_json::from_slice(json)?;
    created(record.try_into()?)
}

fn renamed(json: &[u8]) -> Result<ItemEvent, Cause> {
    let record: NamedV1 = serde_json::from_slice(json)?;
    Ok(ItemEvent::Renamed(Name::parse(&record.name)?))
}

fn icon_changed(json: &[u8]) -> Result<ItemEvent, Cause> {
    let record: IconChangedV1 = serde_json::from_slice(json)?;
    read(record.icon).map(ItemEvent::IconChanged)
}

/// Archiving records nothing: its record is the empty object.
fn empty(json: &[u8], event: ItemEvent) -> Result<ItemEvent, Cause> {
    let record: Map<String, Value> = serde_json::from_slice(json)?;
    record
        .is_empty()
        .then_some(event)
        .ok_or_else(|| "the event holds no field".into())
}

fn named(name: &Name) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(&NamedV1 {
        name: name.as_str().to_owned(),
    })
}

fn labelled(label: &Label) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(&CreatedV2 {
        name: label.name().as_str().to_owned(),
        icon: label.icon().map(owned),
    })
}

/// The record of `event`, under the type names
/// `[created, renamed, archived, unarchived, icon changed]`.
pub(super) fn encode(types: [&'static str; 5], event: &ItemEvent) -> Result<EncodedEvent, Cause> {
    let [created, renamed, archived, unarchived, redrawn] = types;
    let (event_type, version, json) = match event {
        ItemEvent::Created(label) => (created, 2, labelled(label)?),
        ItemEvent::Renamed(name) => (renamed, 1, named(name)?),
        ItemEvent::Archived => (archived, 1, serde_json::to_vec(&Map::new())?),
        ItemEvent::Unarchived => (unarchived, 1, serde_json::to_vec(&Map::new())?),
        ItemEvent::IconChanged(icon) => {
            let record = IconChangedV1 {
                icon: icon.map(owned),
            };
            (redrawn, 1, serde_json::to_vec(&record)?)
        }
    };
    Ok(EncodedEvent::new(event_type, version, json))
}

/// The event of `record`, read with the same type names.
pub(super) fn decode(
    types: [&'static str; 5],
    record: RecordedEvent<'_>,
) -> Result<ItemEvent, Cause> {
    let [initial, retitled, archived, unarchived, redrawn] = types;
    let (json, kind) = (record.json(), record.event_type());
    match record.schema_version() {
        1 if kind == initial => created_v1(json),
        2 if kind == initial => created(serde_json::from_slice(json)?),
        1 if kind == retitled => renamed(json),
        1 if kind == archived => empty(json, ItemEvent::Archived),
        1 if kind == unarchived => empty(json, ItemEvent::Unarchived),
        1 if kind == redrawn => icon_changed(json),
        _ => Err("unknown event".into()),
    }
}
