//! The stored form of the events, one record per released version.

mod terms;
mod version;

use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::Cause;
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::domain::{RecurrenceEvent, Version};
use version::VersionV1;

pub(super) const DECLARED: &str = "recurrences.RecurrenceDeclared";
const EDITED: &str = "recurrences.RecurrenceEdited";
const PAUSED: &str = "recurrences.RecurrencePaused";
const RESUMED: &str = "recurrences.RecurrenceResumed";
const ENDED: &str = "recurrences.RecurrenceEnded";

/// Every `<slice>.<EventName>` of the slice.
pub const EVENT_TYPES: [&str; 5] = [DECLARED, EDITED, PAUSED, RESUMED, ENDED];

#[derive(Serialize, Deserialize)]
struct DeclaredV1 {
    day: String,
    #[serde(flatten)]
    version: VersionV1,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DayV1 {
    day: String,
}

/// Refuses a record holding a field this version does not have.
fn known(unknown: &Map<String, Value>) -> Result<(), Cause> {
    let known = unknown.is_empty().then_some(());
    known.ok_or_else(|| Cause::from("the event holds an unknown field"))
}

fn day_json(day: CalendarDate) -> serde_json::Result<Vec<u8>> {
    serde_json::to_vec(&DayV1 {
        day: day.to_string(),
    })
}

fn day(json: &[u8]) -> Result<CalendarDate, Cause> {
    let record: DayV1 = serde_json::from_slice(json)?;
    Ok(record.day.parse()?)
}

fn declared(json: &[u8]) -> Result<RecurrenceEvent, Cause> {
    let record: DeclaredV1 = serde_json::from_slice(json)?;
    Ok(RecurrenceEvent::Declared {
        day: record.day.parse()?,
        version: record.version.try_into()?,
    })
}

fn edited(json: &[u8]) -> Result<RecurrenceEvent, Cause> {
    let record: VersionV1 = serde_json::from_slice(json)?;
    Ok(RecurrenceEvent::Edited(record.try_into()?))
}

fn declared_json(version: &Version, day: CalendarDate) -> serde_json::Result<Vec<u8>> {
    let day = day.to_string();
    let version = VersionV1::from(version);
    serde_json::to_vec(&DeclaredV1 { day, version })
}

fn version_json(version: &Version) -> serde_json::Result<Vec<u8>> {
    serde_json::to_vec(&VersionV1::from(version))
}

/// The codec of [`RecurrenceEvent`].
#[derive(Debug, Clone, Copy, Default)]
pub struct RecurrenceCodec;

impl EventCodec<RecurrenceEvent> for RecurrenceCodec {
    fn encode(&self, event: &RecurrenceEvent) -> Result<EncodedEvent, Cause> {
        let (event_type, json) = match event {
            RecurrenceEvent::Declared { version, day } => (DECLARED, declared_json(version, *day)),
            RecurrenceEvent::Edited(version) => (EDITED, version_json(version)),
            RecurrenceEvent::Paused(day) => (PAUSED, day_json(*day)),
            RecurrenceEvent::Resumed(day) => (RESUMED, day_json(*day)),
            RecurrenceEvent::Ended(day) => (ENDED, day_json(*day)),
        };
        Ok(EncodedEvent::new(event_type, 1, json?))
    }

    fn decode(&self, record: RecordedEvent<'_>) -> Result<RecurrenceEvent, Cause> {
        let json = record.json();
        match (record.event_type(), record.schema_version()) {
            (DECLARED, 1) => declared(json),
            (EDITED, 1) => edited(json),
            (PAUSED, 1) => day(json).map(RecurrenceEvent::Paused),
            (RESUMED, 1) => day(json).map(RecurrenceEvent::Resumed),
            (ENDED, 1) => day(json).map(RecurrenceEvent::Ended),
            _ => Err("unknown recurrence event".into()),
        }
    }
}
