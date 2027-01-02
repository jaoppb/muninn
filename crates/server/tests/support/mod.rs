//! A database in a directory of its own.

use std::error::Error;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use muninn::app::{AppState, state, state_with_clock};
use muninn::edge::Edge;
use muninn::read_models::registry;
use muninn_accounts::adapters::sqlite::MIGRATIONS as ACCOUNTS;
use muninn_banks::adapters::sqlite::MIGRATIONS as BANKS;
use muninn_cards::adapters::sqlite::MIGRATIONS as CARDS;
use muninn_core::calendar::Clock;
use muninn_entries::adapters::sqlite::MIGRATIONS as ENTRIES;
use muninn_identity::adapters::sqlite::MIGRATIONS;
use muninn_preferences::adapters::sqlite::MIGRATIONS as PREFERENCES;
use muninn_recurrences::adapters::sqlite::MIGRATIONS as RECURRENCES;
use muninn_reports::adapters::sqlite::MIGRATIONS as REPORTS;
use muninn_shared::config::{Config, Registration};
use muninn_shared::store::{Sources, Store, StoreSettings};

/// A new directory under Cargo's scratch space, unique to this process and call.
///
/// # Errors
///
/// When it cannot be created.
pub fn directory() -> Result<PathBuf, Box<dyn Error>> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let name = format!(
        "{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::SeqCst)
    );
    let directory = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let runtime = tokio::runtime::Runtime::new()?;
    drop(runtime.block_on(tokio::fs::remove_dir_all(&directory)));
    runtime.block_on(tokio::fs::create_dir(&directory))?;
    Ok(directory)
}

/// An open store and the directory holding its database.
///
/// # Errors
///
/// When the store does not open.
pub fn store() -> Result<(PathBuf, Store), Box<dyn Error>> {
    let directory = directory()?;
    let store = store_in(&directory)?;
    Ok((directory, store))
}

/// The server's store on the database in `directory`.
///
/// # Errors
///
/// When the store does not open.
pub fn store_in(directory: &Path) -> Result<Store, Box<dyn Error>> {
    let settings = StoreSettings::new(directory.join("muninn.db"), directory.join("master.key"))
        .with_migrations(MIGRATIONS)
        .with_migrations(ENTRIES)
        .with_migrations(ACCOUNTS)
        .with_migrations(CARDS)
        .with_migrations(BANKS)
        .with_migrations(REPORTS)
        .with_migrations(PREFERENCES)
        .with_migrations(RECURRENCES)
        .with_read_models(registry()?);
    let runtime = tokio::runtime::Runtime::new()?;
    let opened = runtime.block_on(Store::open(settings, Sources::default()))?;
    let store = opened.store().clone();
    runtime.block_on(store.behind_read_models())?;
    Ok(store)
}

/// The wired server state on the database in `directory`.
///
/// # Errors
///
/// When it cannot be wired.
pub fn app_in(directory: &Path, registration: Registration) -> Result<AppState, Box<dyn Error>> {
    let store = store_in(directory)?;
    let runtime = tokio::runtime::Runtime::new()?;
    Ok(runtime.block_on(state(store, registration))?)
}

/// [`app_in`], reading the time from `clock`.
///
/// # Errors
///
/// When it cannot be wired.
pub fn app_at(
    directory: &Path,
    registration: Registration,
    clock: Arc<dyn Clock>,
) -> Result<AppState, Box<dyn Error>> {
    let store = store_in(directory)?;
    let runtime = tokio::runtime::Runtime::new()?;
    Ok(runtime.block_on(state_with_clock(store, registration, clock))?)
}

/// What the server is configured with, reached at `url` and with these variables besides.
///
/// # Errors
///
/// When the configuration is refused.
pub fn edge(url: &str, others: &[(&str, &str)]) -> Result<Edge, Box<dyn Error>> {
    let lookup = |name: &str| -> Option<OsString> {
        let fixed = [
            ("MUNINN_DATABASE_PATH", "muninn.db"),
            ("MUNINN_MASTER_KEY_FILE", "master.key"),
            ("MUNINN_PUBLIC_URL", url),
        ];
        let mut all = others.iter().copied().chain(fixed);
        let found = all.find(|(variable, _)| *variable == name);
        found.map(|(_, value)| value.into())
    };
    let runtime = tokio::runtime::Runtime::new()?;
    let config = runtime.block_on(Config::from_lookup(lookup))?;
    Ok(Edge::new(&config))
}

/// Requests to the router.
pub mod http;

/// A wired server.
pub mod server;

/// A server whose clock stands still.
pub mod frozen;

/// Requests header by header.
pub mod raw;

/// The rebuild command.
pub mod rebuild;
