//! The stored form of the events, one record per released version.

mod occurrence;
mod terms;
mod version;

use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::Cause;
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::domain::{Reach, RecurrenceEvent, Version};
use version::VersionV1;

pub(super) const DECLARED: &str = "recurrences.RecurrenceDeclared";
const EDITED: &str = "recurrences.RecurrenceEdited";
const PAUSED: &str = "recurrences.RecurrencePaused";
const RESUMED: &str = "recurrences.RecurrenceResumed";
const ENDED: &str = "recurrences.RecurrenceEnded";

/// Every `<slice>.<EventName>` of the slice.
pub const EVENT_TYPES: [&str; 11] = [
    DECLARED,
    EDITED,
    PAUSED,
    RESUMED,
    ENDED,
    occurrence::CONFIRMED,
    occurrence::ENTRY_VOIDED,
    occurrence::ADJUSTED,
    occurrence::ADJUSTMENT_REMOVED,
    occurrence::SKIPPED,
    occurrence::SKIP_UNDONE,
];

#[derive(Serialize, Deserialize)]
struct DeclaredV1 {
    day: String,
    #[serde(flatten)]
    version: VersionV1,
}

/// From which of its dates a recurrence has occurrences.
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ReachV2 {
    Start,
    Today,
}

/// Version 2 says whether the dates before the day of declaring are occurrences.
#[derive(Serialize, Deserialize)]
struct DeclaredV2 {
    occurrences_from: ReachV2,
    #[serde(flatten)]
    declared: DeclaredV1,
}

impl From<Reach> for ReachV2 {
    fn from(reach: Reach) -> Self {
        match reach {
            Reach::FromStart => Self::Start,
            Reach::FromToday => Self::Today,
        }
    }
}

impl From<ReachV2> for Reach {
    fn from(reach: ReachV2) -> Self {
        match reach {
            ReachV2::Start => Self::FromStart,
            ReachV2::Today => Self::FromToday,
        }
    }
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

fn declared(record: DeclaredV1, reach: Reach) -> Result<RecurrenceEvent, Cause> {
    Ok(RecurrenceEvent::Declared {
        day: record.day.parse()?,
        version: record.version.try_into()?,
        reach,
    })
}

/// Version 1 had no choice: only the dates from the day of declaring on are occurrences.
fn declared_v1(json: &[u8]) -> Result<RecurrenceEvent, Cause> {
    declared(serde_json::from_slice(json)?, Reach::FromToday)
}

fn declared_v2(json: &[u8]) -> Result<RecurrenceEvent, Cause> {
    let record: DeclaredV2 = serde_json::from_slice(json)?;
    declared(record.declared, record.occurrences_from.into())
}

fn edited(json: &[u8]) -> Result<RecurrenceEvent, Cause> {
    let record: VersionV1 = serde_json::from_slice(json)?;
    Ok(RecurrenceEvent::Edited(record.try_into()?))
}

fn declared_json(event: &RecurrenceEvent) -> Result<EncodedEvent, Cause> {
    let RecurrenceEvent::Declared {
        version,
        day,
        reach,
    } = event
    else {
        return Err("not a declaration".into());
    };
    let day = day.to_string();
    let version = VersionV1::from(version);
    let record = DeclaredV2 {
        occurrences_from: (*reach).into(),
        declared: DeclaredV1 { day, version },
    };
    Ok(EncodedEvent::new(DECLARED, 2, serde_json::to_vec(&record)?))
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
            RecurrenceEvent::Declared { .. } => return declared_json(event),
            RecurrenceEvent::Edited(version) => (EDITED, version_json(version)),
            RecurrenceEvent::Paused(day) => (PAUSED, day_json(*day)),
            RecurrenceEvent::Resumed(day) => (RESUMED, day_json(*day)),
            RecurrenceEvent::Ended(day) => (ENDED, day_json(*day)),
            other => return occurrence::encoded(other),
        };
        Ok(EncodedEvent::new(event_type, 1, json?))
    }

    fn decode(&self, record: RecordedEvent<'_>) -> Result<RecurrenceEvent, Cause> {
        let json = record.json();
        match (record.event_type(), record.schema_version()) {
            (DECLARED, 1) => declared_v1(json),
            (DECLARED, 2) => declared_v2(json),
            (EDITED, 1) => edited(json),
            (PAUSED, 1) => day(json).map(RecurrenceEvent::Paused),
            (RESUMED, 1) => day(json).map(RecurrenceEvent::Resumed),
            (ENDED, 1) => day(json).map(RecurrenceEvent::Ended),
            _ => occurrence::decoded(record),
        }
    }
}
