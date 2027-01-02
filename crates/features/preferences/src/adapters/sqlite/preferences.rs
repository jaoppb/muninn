//! The port over the event store and the read model.

use muninn_core::calendar::{Instant, TimeZone};
use muninn_core::event_store::{
    AppendError, EventStream as _, NonEmpty, StreamRef, StreamVersion, StreamWrite,
};
use muninn_core::ids::UserId;
use rusqlite::types::Type;
use rusqlite::{Connection, OptionalExtension as _, Row, params};

use super::display::select_display;
use super::{PreferenceCodec, SqlitePreferences, port_error};
use crate::application::{ChoiceWrite, DisplayWrite, PortError, Preferences, WriteError};
use crate::domain::{Choice, ChoiceChange, DefaultChange, Display, TimeZonePreference};

fn invalid(
    column: usize,
    error: impl std::error::Error + Send + Sync + 'static,
) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(column, Type::Text, Box::new(error))
}

fn zone(row: &Row<'_>, column: usize) -> rusqlite::Result<Option<TimeZone>> {
    let name = row.get::<_, Option<String>>(column)?;
    let parsed = name.map(|name| name.parse()).transpose();
    parsed.map_err(|error| invalid(column, error))
}

fn instant(row: &Row<'_>) -> rusqlite::Result<Instant> {
    row.get(0).map(Instant::from_unix_millis)
}

fn choice(row: &Row<'_>) -> rusqlite::Result<Choice> {
    let version = u64::try_from(row.get::<_, i64>(0)?).map_err(|error| invalid(0, error))?;
    let version = version.try_into().map_err(|error| invalid(0, error))?;
    Ok(Choice::new(zone(row, 1)?, StreamVersion::new(version)))
}

fn select_choice(connection: &Connection, owner: UserId) -> rusqlite::Result<Choice> {
    let query = "SELECT version, zone FROM preferences_time_zone_choices
                 WHERE owner_id = ?1 ORDER BY version DESC LIMIT 1";
    let found = connection.query_row(query, [owner.to_string()], choice);
    Ok(found.optional()?.unwrap_or_default())
}

fn select_choices(connection: &Connection, owner: UserId) -> rusqlite::Result<Vec<ChoiceChange>> {
    let query = "SELECT changed_at, zone FROM preferences_time_zone_choices
                 WHERE owner_id = ?1 ORDER BY version";
    let mut statement = connection.prepare(query)?;
    let found = statement.query_map([owner.to_string()], |row| {
        Ok(ChoiceChange::new(instant(row)?, zone(row, 1)?))
    })?;
    found.collect()
}

fn default_change(row: &Row<'_>) -> rusqlite::Result<DefaultChange> {
    let name = row.get::<_, String>(1)?;
    let zone = name.parse().map_err(|error| invalid(1, error))?;
    Ok(DefaultChange::new(instant(row)?, zone))
}

fn select_defaults(connection: &Connection) -> rusqlite::Result<Vec<DefaultChange>> {
    let query = "SELECT recorded_at, zone FROM preferences_default_time_zones ORDER BY rowid";
    let mut statement = connection.prepare(query)?;
    let found = statement.query_map([], default_change)?;
    found.collect()
}

fn insert_default(connection: &Connection, change: &DefaultChange) -> rusqlite::Result<()> {
    let query = "INSERT INTO preferences_default_time_zones (recorded_at, zone) VALUES (?1, ?2)";
    let row = params![change.moment().unix_millis(), change.zone().name()];
    connection.execute(query, row)?;
    Ok(())
}

pub(super) fn refused(error: AppendError) -> WriteError {
    match error {
        AppendError::VersionConflict { .. } | AppendError::NotFound => WriteError::Stale,
        other => port_error(other).into(),
    }
}

impl SqlitePreferences {
    async fn run<T: Send + 'static>(
        &self,
        job: impl FnOnce(&Connection) -> rusqlite::Result<T> + Send + 'static,
    ) -> Result<T, PortError> {
        let done = self.store().call(move |connection| job(connection));
        done.await.map_err(port_error)
    }
}

impl Preferences for SqlitePreferences {
    async fn choice(&self, owner: UserId) -> Result<Choice, PortError> {
        self.run(move |connection| select_choice(connection, owner))
            .await
    }

    async fn choices(&self, owner: UserId) -> Result<Vec<ChoiceChange>, PortError> {
        self.run(move |connection| select_choices(connection, owner))
            .await
    }

    async fn display(&self, owner: UserId) -> Result<Display, PortError> {
        self.run(move |connection| select_display(connection, owner))
            .await
    }

    async fn pick(&self, change: DisplayWrite) -> Result<(), WriteError> {
        self.append_display(change).await
    }

    async fn defaults(&self) -> Result<Vec<DefaultChange>, PortError> {
        self.run(select_defaults).await
    }

    async fn write(&self, change: ChoiceWrite) -> Result<(), WriteError> {
        let events = NonEmpty::new(change.event().clone());
        let write = StreamWrite::new(change.expected(), events, change.context());
        let stream = StreamRef::new(change.owner(), change.owner());
        let choices = self
            .store()
            .events::<TimeZonePreference, _>(PreferenceCodec);
        let appended = choices.append(stream, write).await;
        appended.map(drop).map_err(refused)
    }

    async fn record_default(&self, change: DefaultChange) -> Result<(), PortError> {
        self.run(move |connection| insert_default(connection, &change))
            .await
    }
}
