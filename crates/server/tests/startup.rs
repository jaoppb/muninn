//! Serving refuses read models that are behind; `rebuild` catches them up.

use std::error::Error;
use std::ffi::OsString;
use std::path::Path;

use muninn::startup::{StartupError, rebuild, store_to_serve};
use muninn_shared::config::Config;
use muninn_shared::store::events::StoredEvent;
use muninn_shared::store::read_models::{ReadModel, ReadModels, Selection};
use rusqlite::Transaction;

#[cfg(test)]
pub mod support;

type Cause = Box<dyn Error + Send + Sync>;
type Outcome<T> = Result<T, Box<dyn Error>>;

/// A read model with no tables: only its row matters here.
#[derive(Debug, Clone, Copy)]
struct Empty {
    name: &'static str,
    revision: u32,
}

const FIRST: Empty = Empty {
    name: "test.first",
    revision: 1,
};

const SECOND: Empty = Empty {
    name: "test.second",
    revision: 1,
};

impl ReadModel for Empty {
    fn name(&self) -> &'static str {
        self.name
    }

    fn revision(&self) -> u32 {
        self.revision
    }

    fn event_types(&self) -> &'static [&'static str] {
        &[]
    }

    fn apply(&self, _: &Transaction<'_>, _: &StoredEvent) -> Result<(), Cause> {
        Ok(())
    }

    fn reset(&self, _: &Transaction<'_>) -> Result<(), Cause> {
        Ok(())
    }
}

fn registry(models: &[Empty]) -> Outcome<ReadModels> {
    let registry = models
        .iter()
        .try_fold(ReadModels::default(), |registry, model| {
            registry.with(*model)
        });
    Ok(registry?)
}

fn run<T>(future: impl Future<Output = T>) -> Outcome<T> {
    Ok(tokio::runtime::Runtime::new()?.block_on(future))
}

fn config(directory: &Path) -> Outcome<Config> {
    let lookup = |name: &str| match name {
        "MUNINN_DATABASE_PATH" => Some(directory.join("muninn.db").into_os_string()),
        "MUNINN_MASTER_KEY_FILE" => Some(directory.join("master.key").into_os_string()),
        "MUNINN_PUBLIC_URL" => Some(OsString::from("http://localhost")),
        _ => None,
    };
    Ok(run(Config::from_lookup(lookup))??)
}

/// Writes a row into `events`, as an append by a server without the read models would.
fn add_event(directory: &Path) -> Outcome<rusqlite::Connection> {
    let insert = "INSERT INTO events (event_id, stream_type, stream_id, version, event_type,
        schema_version, payload_scheme, payload, owner_id, actor_id, occurred_at, recorded_at,
        correlation_id) VALUES ('e', 'test.t', 's', 1, 'test.E', 1, 1, X'00', 'o', 'o', 0, 0, 'c')";
    let raw = rusqlite::Connection::open(directory.join("muninn.db"))?;
    raw.execute(insert, [])?;
    Ok(raw)
}

fn serve(config: &Config, models: &[Empty]) -> Outcome<Result<(), StartupError>> {
    let serving = store_to_serve(config.server(), registry(models)?);
    Ok(run(serving)?.map(drop))
}

/// The message of a start refused because read models are behind.
fn refusal(config: &Config, models: &[Empty]) -> Outcome<String> {
    match serve(config, models)? {
        Err(refused @ StartupError::Behind { .. }) => Ok(refused.to_string()),
        other => Err(format!("not behind: {other:?}").into()),
    }
}

/// A database that served `models` once and then got an event.
fn database_with_an_event(models: &[Empty]) -> Outcome<Config> {
    let directory = support::directory()?;
    let config = config(&directory)?;
    serve(&config, models)??;
    add_event(&directory)?.execute("UPDATE read_models SET last_sequence = 1", [])?;
    Ok(config)
}

#[test]
fn a_fresh_database_starts_and_starts_again() {
    let config = config(&support::directory().unwrap()).unwrap();
    serve(&config, &[FIRST, SECOND]).unwrap().unwrap();
    serve(&config, &[FIRST, SECOND]).unwrap().unwrap();
}

#[test]
fn a_missing_row_refuses_the_start_and_names_the_command() {
    let config = database_with_an_event(&[FIRST]).unwrap();
    let message = refusal(&config, &[FIRST, SECOND]).unwrap();
    assert!(
        message.contains("`muninn read-models rebuild test.second`"),
        "{message}"
    );
}

#[test]
fn a_changed_revision_refuses_the_start() {
    let config = database_with_an_event(&[FIRST]).unwrap();
    let newer = Empty {
        revision: 2,
        ..FIRST
    };
    let message = refusal(&config, &[newer]).unwrap();
    assert!(message.contains("rebuild test.first"), "{message}");
}

#[test]
fn an_older_last_sequence_refuses_the_start_naming_every_read_model() {
    let directory = support::directory().unwrap();
    let config = config(&directory).unwrap();
    serve(&config, &[FIRST, SECOND]).unwrap().unwrap();
    add_event(&directory).unwrap();
    let message = refusal(&config, &[FIRST, SECOND]).unwrap();
    assert!(message.contains("test.first, test.second"), "{message}");
    assert!(message.contains("rebuild --all"), "{message}");
}

#[test]
fn a_rebuild_never_creates_a_database() {
    let directory = support::directory().unwrap();
    let config = config(&directory).unwrap();
    let models = registry(&[FIRST]).unwrap();
    let refused = run(rebuild(config.server(), models, &Selection::All)).unwrap();
    assert!(
        matches!(refused, Err(StartupError::NoDatabase)),
        "{refused:?}"
    );
    assert!(!directory.join("muninn.db").exists());
}
