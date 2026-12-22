//! A read model for the tests: one row per applied event, in a table of its own.

use muninn_core::event_store::Cause;
use muninn_shared::store::events::{StoredEvent, StoredPayload};
use muninn_shared::store::migrations::{Migration, SliceMigrations};
use muninn_shared::store::read_models::{ReadModel, ReadModels};
use muninn_shared::store::{Sources, Store, StoreSettings};
use rusqlite::{Transaction, params};

use super::support::{Outcome, Scratch, run};

const TABLES: &[Migration] = &[Migration::new(
    1,
    "CREATE TABLE tally (model TEXT, sequence INTEGER, stream_id TEXT, record BLOB) STRICT;",
)];

/// What a test model is called and does.
#[derive(Debug, Clone, Copy)]
pub(super) struct Tally {
    pub(super) name: &'static str,
    pub(super) revision: u32,
    pub(super) refuses: Option<&'static str>,
}

pub(super) const ALL_EVENTS: Tally = Tally {
    name: "test.all",
    revision: 1,
    refuses: None,
};

pub(super) const SECOND: Tally = Tally {
    name: "test.second",
    revision: 1,
    refuses: None,
};

impl ReadModel for Tally {
    fn name(&self) -> &'static str {
        self.name
    }

    fn revision(&self) -> u32 {
        self.revision
    }

    fn event_types(&self) -> &'static [&'static str] {
        &["test.Opened", "test.Counted"]
    }

    fn apply(&self, transaction: &Transaction<'_>, event: &StoredEvent) -> Result<(), Cause> {
        let envelope = event.envelope();
        let refused = self.refuses == Some(envelope.kind().event_type());
        (!refused).then_some(()).ok_or("refused")?;
        let record = match event.payload() {
            StoredPayload::Json(record) => Some(record),
            StoredPayload::KeyDestroyed => None,
        };
        let record = record.ok_or("no record")?;
        let row = params![
            self.name,
            i64::try_from(envelope.header().sequence())?,
            envelope.stream().stream_id().to_string(),
            record,
        ];
        transaction.execute("INSERT INTO tally VALUES (?1, ?2, ?3, ?4)", row)?;
        Ok(())
    }

    fn reset(&self, transaction: &Transaction<'_>) -> Result<(), Cause> {
        transaction.execute("DELETE FROM tally WHERE model = ?1", [self.name])?;
        Ok(())
    }
}

/// The store on `scratch` with these read models.
pub(super) fn open(scratch: &Scratch, tallies: &[Tally]) -> Outcome<Store> {
    let registry = tallies
        .iter()
        .try_fold(ReadModels::default(), |registry, tally| {
            registry.with(*tally)
        })?;
    let settings = StoreSettings::new(scratch.database(), scratch.key())
        .with_migrations(SliceMigrations::new("tally", TABLES))
        .with_read_models(registry);
    Ok(run(Store::open(settings, Sources::default()))??
        .store()
        .clone())
}

/// The store after the start-up check, which gives a fresh database its rows.
pub(super) fn started(scratch: &Scratch, tallies: &[Tally]) -> Outcome<Store> {
    let store = open(scratch, tallies)?;
    let behind = run(store.behind_read_models())??;
    behind
        .is_empty()
        .then_some(store)
        .ok_or_else(|| format!("behind: {behind:?}").into())
}

/// Every row of a query, each column printed.
pub(super) fn rows(scratch: &Scratch, query: &str) -> Outcome<Vec<String>> {
    let raw = scratch.raw()?;
    let mut statement = raw.prepare(query)?;
    let columns = statement.column_count();
    let rows = statement.query_map([], |row| {
        let values = (0..columns).map(|column| row.get::<_, rusqlite::types::Value>(column));
        Ok(format!(
            "{:?}",
            values.collect::<rusqlite::Result<Vec<_>>>()?
        ))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub(super) fn tally(scratch: &Scratch) -> Outcome<Vec<String>> {
    rows(scratch, "SELECT * FROM tally ORDER BY model, sequence")
}

pub(super) fn recorded(scratch: &Scratch) -> Outcome<Vec<String>> {
    rows(scratch, "SELECT * FROM read_models ORDER BY name")
}
