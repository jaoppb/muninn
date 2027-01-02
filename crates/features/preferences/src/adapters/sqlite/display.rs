//! The language and theme half of the port.

use muninn_core::event_store::{
    Aggregate, EventStream as _, NonEmpty, StreamRef, StreamVersion, StreamWrite,
};
use muninn_core::ids::UserId;
use muninn_core::locale::Locale;
use rusqlite::types::Type;
use rusqlite::{Connection, Row};

use super::SqlitePreferences;
use super::display_codec::DisplayCodec;
use super::preferences::refused;
use crate::application::{DisplayWrite, WriteError};
use crate::domain::{Display, DisplayEvent, LocalePreference, Theme, ThemePreference};

fn invalid(column: usize) -> rusqlite::Error {
    let cause = Box::from("an unknown preference value");
    rusqlite::Error::FromSqlConversionFailure(column, Type::Text, cause)
}

/// The change a row records, and the version of its stream.
struct Recorded {
    event: DisplayEvent,
    version: StreamVersion,
}

fn row(row: &Row<'_>) -> rusqlite::Result<Recorded> {
    let setting = row.get::<_, String>(0)?;
    let number = u64::try_from(row.get::<_, i64>(1)?).map_err(|_| invalid(1))?;
    let version = number.try_into().map_err(|_| invalid(1))?;
    let value = row.get::<_, String>(2)?;
    let event = match setting.as_str() {
        "locale" => Locale::from_tag(&value).map(DisplayEvent::LocaleChosen),
        _ => Theme::from_name(&value).map(DisplayEvent::ThemeChosen),
    };
    Ok(Recorded {
        event: event.ok_or_else(|| invalid(2))?,
        version: StreamVersion::new(version),
    })
}

pub(super) fn select_display(connection: &Connection, owner: UserId) -> rusqlite::Result<Display> {
    let query = "SELECT setting, version, value FROM preferences_display_choices
                 WHERE owner_id = ?1";
    let mut statement = connection.prepare(query)?;
    let found = statement.query_map([owner.to_string()], row)?;
    found
        .into_iter()
        .try_fold(Display::default(), |display, change| {
            let recorded = change?;
            Ok(display.with(recorded.event, recorded.version))
        })
}

impl SqlitePreferences {
    async fn append_to<A>(&self, change: DisplayWrite) -> Result<(), WriteError>
    where
        A: Aggregate<Event = DisplayEvent, Identity = UserId> + Send + 'static,
    {
        let events = NonEmpty::new(change.event());
        let write = StreamWrite::new(change.expected(), events, change.context());
        let stream = StreamRef::<A>::new(change.owner(), change.owner());
        let streams = self.store().events::<A, _>(DisplayCodec);
        let appended = streams.append(stream, write).await;
        appended.map(drop).map_err(refused)
    }

    pub(super) async fn append_display(&self, change: DisplayWrite) -> Result<(), WriteError> {
        match change.event() {
            DisplayEvent::LocaleChosen(_) => self.append_to::<LocalePreference>(change).await,
            DisplayEvent::ThemeChosen(_) => self.append_to::<ThemePreference>(change).await,
        }
    }
}
