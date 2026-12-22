//! File modes: the database and its directory belong to their owner alone.

use std::io::{self, ErrorKind};
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use tokio::fs::{DirBuilder, OpenOptions};

/// Creates the directory of `database` with mode `0700` when it is missing (its parent must
/// exist), and the database file with mode `0600`. SQLite gives its WAL and shared-memory files
/// the mode of the database. Nothing that exists is changed.
///
/// # Errors
///
/// When either cannot be created.
pub(in super::super) async fn prepare(database: &Path) -> io::Result<()> {
    if let Some(directory) = database
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
    {
        ignore_existing(DirBuilder::new().mode(0o700).create(directory).await)?;
    }
    let mut options = OpenOptions::new();
    options.write(true).create_new(true).mode(0o600);
    ignore_existing(options.open(database).await.map(drop))
}

fn ignore_existing(created: io::Result<()>) -> io::Result<()> {
    match created {
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Ok(()),
        other => other,
    }
}

/// Whether any group or other permission bit of `path` is set.
///
/// # Errors
///
/// When the file cannot be inspected.
pub(in super::super) async fn readable_by_others(path: &Path) -> io::Result<bool> {
    let mode = tokio::fs::metadata(path).await?.permissions().mode();
    Ok(mode & 0o077 != 0)
}
