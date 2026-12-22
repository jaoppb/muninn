//! A database in a directory of its own.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use muninn::app::{AppState, state};
use muninn::read_models::registry;
use muninn_identity::adapters::sqlite::MIGRATIONS;
use muninn_shared::config::Registration;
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

/// Requests to the router.
pub mod http;

/// A wired server.
pub mod server;
