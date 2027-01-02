//! The stored form of the events, one record per released version.

use muninn_core::calendar::TimeZone;
use muninn_core::event_store::Cause;
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::domain::PreferenceEvent;

const CHOSEN: &str = "preferences.TimeZoneChosen";
const CLEARED: &str = "preferences.TimeZoneCleared";

/// Every `<slice>.<EventName>` of the slice.
pub const EVENT_TYPES: [&str; 2] = [CHOSEN, CLEARED];

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ChosenV1 {
    zone: String,
}

fn chosen(json: &[u8]) -> Result<PreferenceEvent, Cause> {
    let record: ChosenV1 = serde_json::from_slice(json)?;
    let zone: TimeZone = record.zone.parse()?;
    Ok(PreferenceEvent::TimeZoneChosen(zone))
}

fn chosen_json(zone: &TimeZone) -> Result<Vec<u8>, Cause> {
    let zone = zone.name().to_owned();
    Ok(serde_json::to_vec(&ChosenV1 { zone })?)
}

/// Clearing records nothing: its record is the empty object.
fn cleared(json: &[u8]) -> Result<PreferenceEvent, Cause> {
    let record: Map<String, Value> = serde_json::from_slice(json)?;
    record
        .is_empty()
        .then_some(PreferenceEvent::TimeZoneCleared)
        .ok_or_else(|| "the event holds no field".into())
}

/// The codec of [`PreferenceEvent`].
#[derive(Debug, Clone, Copy, Default)]
pub struct PreferenceCodec;

impl EventCodec<PreferenceEvent> for PreferenceCodec {
    fn encode(&self, event: &PreferenceEvent) -> Result<EncodedEvent, Cause> {
        let (event_type, json) = match event {
            PreferenceEvent::TimeZoneChosen(zone) => (CHOSEN, chosen_json(zone)?),
            PreferenceEvent::TimeZoneCleared => (CLEARED, serde_json::to_vec(&Map::new())?),
        };
        Ok(EncodedEvent::new(event_type, 1, json))
    }

    fn decode(&self, record: RecordedEvent<'_>) -> Result<PreferenceEvent, Cause> {
        let json = record.json();
        match (record.event_type(), record.schema_version()) {
            (CHOSEN, 1) => chosen(json),
            (CLEARED, 1) => cleared(json),
            _ => Err("unknown preference event".into()),
        }
    }
}
