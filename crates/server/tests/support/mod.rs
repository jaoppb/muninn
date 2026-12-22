//! A database in a directory of its own.

use std::error::Error;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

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
    let settings = StoreSettings::new(directory.join("muninn.db"), directory.join("master.key"));
    let runtime = tokio::runtime::Runtime::new()?;
    let opened = runtime.block_on(Store::open(settings, Sources::default()))?;
    Ok((directory, opened.store().clone()))
}
