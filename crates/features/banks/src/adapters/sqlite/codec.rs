//! The stored JSON of the bank events. One wire struct per released version, never changed.

use muninn_core::color::Color;
use muninn_core::event_store::Cause;
use muninn_core::icon::Icon;
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::domain::{BankDetails, BankEvent, BankLabel, BankName, KnownBank};

pub(super) const CREATED: &str = "banks.BankCreated";
pub(super) const RENAMED: &str = "banks.BankRenamed";
pub(super) const ARCHIVED: &str = "banks.BankArchived";
pub(super) const UNARCHIVED: &str = "banks.BankUnarchived";
pub(super) const ICON_CHANGED: &str = "banks.BankIconChanged";
pub(super) const COLOR_CHANGED: &str = "banks.BankColorChanged";

/// The stored types of the bank events.
pub const EVENT_TYPES: [&str; 6] = [
    CREATED,
    RENAMED,
    ARCHIVED,
    UNARCHIVED,
    ICON_CHANGED,
    COLOR_CHANGED,
];

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CreatedV1 {
    name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    icon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    known: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RenamedV1 {
    name: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct IconChangedV1 {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    icon: Option<String>,
}

fn icon(key: Option<String>) -> Result<Option<Icon>, Cause> {
    Ok(key.map(|key| Icon::parse(&key)).transpose()?)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ColorChangedV1 {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    color: Option<String>,
}

fn color(key: Option<String>) -> Result<Option<Color>, Cause> {
    Ok(key.map(|key| Color::parse(&key)).transpose()?)
}

fn tinted(color: Option<Color>) -> Option<String> {
    color.map(Color::key).map(str::to_owned)
}

fn owned(icon: Option<Icon>) -> Option<String> {
    icon.map(Icon::key).map(str::to_owned)
}

fn renamed_record(name: &BankName) -> Result<Vec<u8>, serde_json::Error> {
    let name = name.as_str().to_owned();
    serde_json::to_vec(&RenamedV1 { name })
}

fn icon_record(icon: Option<Icon>) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(&IconChangedV1 { icon: owned(icon) })
}

fn created_record(details: &BankDetails) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(&CreatedV1 {
        name: details.label().name().as_str().to_owned(),
        icon: owned(details.label().icon()),
        color: tinted(details.label().color()),
        known: details.known().map(|known| known.key().to_owned()),
    })
}

fn created(json: &[u8]) -> Result<BankEvent, Cause> {
    let record: CreatedV1 = serde_json::from_slice(json)?;
    let label = BankLabel::new(BankName::parse(&record.name)?, icon(record.icon)?);
    let label = label.tinted(color(record.color)?);
    let known = record
        .known
        .map(|key| KnownBank::find(&key).ok_or("unknown bank"));
    let details = BankDetails::new(label, known.transpose()?);
    Ok(BankEvent::Created(details))
}

fn renamed(json: &[u8]) -> Result<BankEvent, Cause> {
    let record: RenamedV1 = serde_json::from_slice(json)?;
    Ok(BankEvent::Renamed(BankName::parse(&record.name)?))
}

fn icon_changed(json: &[u8]) -> Result<BankEvent, Cause> {
    let record: IconChangedV1 = serde_json::from_slice(json)?;
    icon(record.icon).map(BankEvent::IconChanged)
}

/// Archiving records nothing: its record is the empty object.
fn color_record(color: Option<Color>) -> Result<Vec<u8>, serde_json::Error> {
    let color = tinted(color);
    serde_json::to_vec(&ColorChangedV1 { color })
}

fn color_changed(json: &[u8]) -> Result<BankEvent, Cause> {
    let record: ColorChangedV1 = serde_json::from_slice(json)?;
    color(record.color).map(BankEvent::ColorChanged)
}

fn empty(json: &[u8], event: BankEvent) -> Result<BankEvent, Cause> {
    let record: Map<String, Value> = serde_json::from_slice(json)?;
    record
        .is_empty()
        .then_some(event)
        .ok_or_else(|| "the event holds no field".into())
}

/// The codec of [`BankEvent`].
#[derive(Debug, Clone, Copy, Default)]
pub struct BankCodec;

impl EventCodec<BankEvent> for BankCodec {
    fn encode(&self, event: &BankEvent) -> Result<EncodedEvent, Cause> {
        let nothing = || serde_json::to_vec(&Map::new());
        let (event_type, json) = match event {
            BankEvent::Created(details) => (CREATED, created_record(details)?),
            BankEvent::Renamed(name) => (RENAMED, renamed_record(name)?),
            BankEvent::Archived => (ARCHIVED, nothing()?),
            BankEvent::Unarchived => (UNARCHIVED, nothing()?),
            BankEvent::IconChanged(icon) => (ICON_CHANGED, icon_record(*icon)?),
            BankEvent::ColorChanged(color) => (COLOR_CHANGED, color_record(*color)?),
        };
        Ok(EncodedEvent::new(event_type, 1, json))
    }

    fn decode(&self, record: RecordedEvent<'_>) -> Result<BankEvent, Cause> {
        let json = record.json();
        match (record.event_type(), record.schema_version()) {
            (CREATED, 1) => created(json),
            (RENAMED, 1) => renamed(json),
            (ARCHIVED, 1) => empty(json, BankEvent::Archived),
            (UNARCHIVED, 1) => empty(json, BankEvent::Unarchived),
            (ICON_CHANGED, 1) => icon_changed(json),
            (COLOR_CHANGED, 1) => color_changed(json),
            _ => Err("unknown bank event".into()),
        }
    }
}
