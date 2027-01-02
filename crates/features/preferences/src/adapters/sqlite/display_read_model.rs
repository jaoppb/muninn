//! `preferences.display_choices`: the language and the theme each person chose last.

use muninn_core::event_store::Cause;
use muninn_shared::store::events::{EventCodec as _, RecordedEvent, StoredEvent, StoredPayload};
use muninn_shared::store::read_models::ReadModel;
use rusqlite::{Transaction, params};

use super::display_codec::{DISPLAY_EVENT_TYPES, DisplayCodec};
use crate::domain::DisplayEvent;

/// The read model of language and theme choices.
#[derive(Debug, Clone, Copy, Default)]
pub struct DisplayReadModel;

fn decoded(event: &StoredEvent) -> Result<DisplayEvent, Cause> {
    let kind = event.envelope().kind();
    let StoredPayload::Json(json) = event.payload() else {
        return Err("the record of the choice is gone".into());
    };
    let record = RecordedEvent::new(kind.event_type(), kind.schema_version(), json);
    DisplayCodec.decode(record)
}

/// The `setting` and `value` columns of an event.
struct Columns {
    setting: &'static str,
    value: &'static str,
}

const fn columns(event: DisplayEvent) -> Columns {
    let (setting, value) = match event {
        DisplayEvent::LocaleChosen(locale) => ("locale", locale.tag()),
        DisplayEvent::ThemeChosen(theme) => ("theme", theme.name()),
    };
    Columns { setting, value }
}

impl ReadModel for DisplayReadModel {
    fn name(&self) -> &'static str {
        "preferences.display_choices"
    }

    fn revision(&self) -> u32 {
        1
    }

    fn event_types(&self) -> &'static [&'static str] {
        &DISPLAY_EVENT_TYPES
    }

    fn apply(&self, transaction: &Transaction<'_>, event: &StoredEvent) -> Result<(), Cause> {
        let Columns { setting, value } = columns(decoded(event)?);
        let stream = event.envelope().stream();
        let row = params![
            stream.owner().to_string(),
            setting,
            i64::try_from(stream.version().get().get())?,
            value,
        ];
        let query = "INSERT OR REPLACE INTO preferences_display_choices
                     (owner_id, setting, version, value) VALUES (?1, ?2, ?3, ?4)";
        transaction.execute(query, row)?;
        Ok(())
    }

    fn reset(&self, transaction: &Transaction<'_>) -> Result<(), Cause> {
        transaction.execute("DELETE FROM preferences_display_choices", [])?;
        Ok(())
    }
}
