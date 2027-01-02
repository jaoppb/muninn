//! `preferences.time_zone_choices`: one row per choice a person made.

use muninn_core::calendar::TimeZone;
use muninn_core::event_store::Cause;
use muninn_shared::store::events::{EventCodec as _, RecordedEvent, StoredEvent, StoredPayload};
use muninn_shared::store::read_models::ReadModel;
use rusqlite::{Transaction, params};

use super::EVENT_TYPES;
use super::codec::PreferenceCodec;
use crate::domain::PreferenceEvent;

/// The read model of time zone choices.
#[derive(Debug, Clone, Copy, Default)]
pub struct PreferencesReadModel;

fn decoded(event: &StoredEvent) -> Result<PreferenceEvent, Cause> {
    let kind = event.envelope().kind();
    let StoredPayload::Json(json) = event.payload() else {
        return Err("the record of the choice is gone".into());
    };
    let record = RecordedEvent::new(kind.event_type(), kind.schema_version(), json);
    PreferenceCodec.decode(record)
}

impl ReadModel for PreferencesReadModel {
    fn name(&self) -> &'static str {
        "preferences.time_zone_choices"
    }

    fn revision(&self) -> u32 {
        1
    }

    fn event_types(&self) -> &'static [&'static str] {
        &EVENT_TYPES
    }

    fn apply(&self, transaction: &Transaction<'_>, event: &StoredEvent) -> Result<(), Cause> {
        let chosen = decoded(event)?;
        let stream = event.envelope().stream();
        let row = params![
            stream.owner().to_string(),
            i64::try_from(stream.version().get().get())?,
            event.envelope().context().occurred_at().unix_millis(),
            chosen.zone().map(TimeZone::name),
        ];
        let query = "INSERT INTO preferences_time_zone_choices
                     (owner_id, version, changed_at, zone) VALUES (?1, ?2, ?3, ?4)";
        transaction.execute(query, row)?;
        Ok(())
    }

    fn reset(&self, transaction: &Transaction<'_>) -> Result<(), Cause> {
        transaction.execute("DELETE FROM preferences_time_zone_choices", [])?;
        Ok(())
    }
}
