//! [`Banks`] over the read model and the event stream.

use muninn_core::Uuid;
use muninn_core::calendar::Instant;
use muninn_core::color::Color;
use muninn_core::event_store::{
    AppendError, Cause, EventStream as _, ExpectedVersion, NonEmpty, StreamRef, StreamVersion,
    StreamWrite,
};
use muninn_core::icon::Icon;
use muninn_core::ids::UserId;
use muninn_core::text::SearchKey;
use rusqlite::{Connection, OptionalExtension as _, Row, params};

use super::{BankCodec, SqliteBanks, port_error};
use crate::application::{BankChange, Banks, Filter, PageQuery, PortError, WriteError};
use crate::domain::{
    Bank, BankDetails, BankEvent, BankId, BankKey, BankLabel, BankName, BankProfile, BankState,
    KnownBank, NameKey,
};

const SELECT: &str =
    "SELECT bank_id, owner_id, name, icon, known_key, archived_at, version, color FROM banks_banks";

/// A column that does not hold what the adapter wrote.
fn invalid(column: usize, error: impl Into<Cause>) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(column, rusqlite::types::Type::Text, error.into())
}

fn uuid(row: &Row<'_>, column: usize) -> rusqlite::Result<Uuid> {
    let text: String = row.get(column)?;
    Uuid::parse_str(&text).map_err(|error| invalid(column, error))
}

fn color(row: &Row<'_>) -> rusqlite::Result<Option<Color>> {
    let key: Option<String> = row.get(7)?;
    let color = key.map(|key| Color::parse(&key)).transpose();
    color.map_err(|error| invalid(7, error))
}

fn details(row: &Row<'_>) -> rusqlite::Result<BankDetails> {
    let name = BankName::parse(&row.get::<_, String>(2)?).map_err(|error| invalid(2, error))?;
    let icon: Option<String> = row.get(3)?;
    let icon = icon.map(|key| Icon::parse(&key)).transpose();
    let icon = icon.map_err(|error| invalid(3, error))?;
    let known: Option<String> = row.get(4)?;
    let known = known.map(|key| KnownBank::find(&key).ok_or("unknown bank"));
    let known = known.transpose().map_err(|error| invalid(4, error))?;
    let label = BankLabel::new(name, icon).tinted(color(row)?);
    Ok(BankDetails::new(label, known))
}

fn bank(row: &Row<'_>) -> rusqlite::Result<Bank> {
    let bank = Bank::new(details(row)?);
    if row.get::<_, Option<i64>>(5)?.is_none() {
        return Ok(bank);
    }
    let archived = bank.after(&BankEvent::Archived);
    archived.map_err(|error| invalid(5, error))
}

fn profile(row: &Row<'_>) -> rusqlite::Result<BankProfile> {
    let owner = UserId::from(uuid(row, 1)?);
    let key = BankKey::new(owner, BankId::from(uuid(row, 0)?));
    let version = u64::try_from(row.get::<_, i64>(6)?).map_err(|error| invalid(6, error))?;
    let version = version.try_into().map_err(|error| invalid(6, error))?;
    let version = StreamVersion::new(version);
    let since = row
        .get::<_, Option<i64>>(5)?
        .map(Instant::from_unix_millis);
    Ok(BankProfile::new(key, bank(row)?, version).since(since))
}

fn select_by_id(connection: &Connection, bank_id: BankId) -> rusqlite::Result<Option<BankProfile>> {
    let query = format!("{SELECT} WHERE bank_id = ?1");
    let found = connection.query_row(&query, [bank_id.to_string()], profile);
    found.optional()
}

fn select_named(
    connection: &Connection,
    owner: UserId,
    name: &NameKey,
) -> rusqlite::Result<Option<BankProfile>> {
    let query = format!("{SELECT} WHERE owner_id = ?1 AND name_key = ?2");
    let row = params![owner.to_string(), name.as_str()];
    connection.query_row(&query, row, profile).optional()
}

fn select_held(connection: &Connection, owner: UserId) -> rusqlite::Result<Vec<BankProfile>> {
    let query = format!("{SELECT} WHERE owner_id = ?1");
    let mut statement = connection.prepare(&query)?;
    let banks = statement.query_map([owner.to_string()], profile)?;
    banks.collect()
}

const fn archived(filter: Filter) -> Option<bool> {
    match filter {
        Filter::All => None,
        Filter::Only(state) => Some(matches!(state, BankState::Archived)),
    }
}

fn select_page(
    connection: &Connection,
    owner: UserId,
    page: &PageQuery,
) -> rusqlite::Result<Vec<BankProfile>> {
    let query = format!(
        "{SELECT} WHERE owner_id = ?1 AND (?2 IS NULL OR (archived_at IS NOT NULL) = ?2)
         AND (?3 IS NULL OR instr(name_key, ?3) > 0)
         AND (?4 IS NULL OR name_key >
              (SELECT name_key FROM banks_banks WHERE bank_id = ?4 AND owner_id = ?1))
         ORDER BY name_key LIMIT ?5"
    );
    let row = params![
        owner.to_string(),
        archived(page.filter()),
        page.search().map(SearchKey::as_str),
        page.cursor().map(|bank_id| bank_id.to_string()),
        page.reach(),
    ];
    let mut statement = connection.prepare(&query)?;
    let banks = statement.query_map(row, profile)?;
    banks.collect()
}

const fn named_by(event: &BankEvent) -> Option<&BankName> {
    match event {
        BankEvent::Created(details) => Some(details.label().name()),
        BankEvent::Renamed(name) => Some(name),
        BankEvent::Archived
        | BankEvent::Unarchived
        | BankEvent::IconChanged(_)
        | BankEvent::ColorChanged(_) => None,
    }
}

impl SqliteBanks {
    async fn read<T: Send + 'static>(
        &self,
        job: impl FnOnce(&Connection) -> rusqlite::Result<T> + Send + 'static,
    ) -> Result<T, PortError> {
        let done = self.store().call(move |connection| job(connection));
        done.await.map_err(port_error)
    }

    /// Why an append failed: the read model refuses a taken name.
    async fn refused(&self, change: &BankChange, error: AppendError) -> WriteError {
        use AppendError::{NotFound, VersionConflict};
        let new = change.expected() == ExpectedVersion::NoStream;
        match error {
            VersionConflict { .. } | NotFound if new => WriteError::IdTaken,
            VersionConflict { .. } => WriteError::Stale,
            other => self.unless_named(change, other).await,
        }
    }

    async fn unless_named(&self, change: &BankChange, error: AppendError) -> WriteError {
        let holder = match named_by(change.event()).map(BankName::key) {
            Some(name) => self.named(change.key().owner(), &name).await,
            None => Ok(None),
        };
        let taken = holder.map(|bank| bank.is_some_and(|bank| bank.key() != change.key()));
        match taken {
            Ok(true) => WriteError::NameTaken,
            _ => port_error(error).into(),
        }
    }
}

impl Banks for SqliteBanks {
    async fn by_id(&self, bank_id: BankId) -> Result<Option<BankProfile>, PortError> {
        self.read(move |connection| select_by_id(connection, bank_id))
            .await
    }

    async fn named(&self, owner: UserId, name: &NameKey) -> Result<Option<BankProfile>, PortError> {
        let name = name.clone();
        self.read(move |connection| select_named(connection, owner, &name))
            .await
    }

    async fn held(&self, owner: UserId) -> Result<Vec<BankProfile>, PortError> {
        self.read(move |connection| select_held(connection, owner))
            .await
    }

    async fn list(&self, owner: UserId, query: PageQuery) -> Result<Vec<BankProfile>, PortError> {
        self.read(move |connection| select_page(connection, owner, &query))
            .await
    }

    async fn write(&self, change: BankChange) -> Result<(), WriteError> {
        let key = change.key();
        let events = NonEmpty::new(change.event().clone());
        let write = StreamWrite::new(change.expected(), events, change.context());
        let stream = StreamRef::new(key.owner(), key.bank_id());
        let banks = self.store().events::<Bank, _>(BankCodec);
        match banks.append(stream, write).await {
            Ok(_) => Ok(()),
            Err(error) => Err(self.refused(&change, error).await),
        }
    }
}
