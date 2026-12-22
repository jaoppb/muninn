//! Files that other users of the host can read, or a key kept beside what it protects.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use crate::store::sqlite::readable_by_others;

/// A file that is less private than the threat model asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileWarning {
    /// The database has group or other permission bits.
    DatabaseReadable(PathBuf),
    /// The database's directory has group or other permission bits.
    DirectoryOpen(PathBuf),
    /// The master key file has group or other permission bits.
    KeyReadable(PathBuf),
    /// The master key file sits in the database's directory.
    KeyBesideDatabase(PathBuf),
}

const DATABASE: &str = "the database is accessible to other users";
const DIRECTORY: &str = "the database directory is accessible to other users";
const KEY: &str = "the master key file is accessible to other users";
const BESIDE: &str = "the master key file sits beside the database, so one copy takes both";

impl fmt::Display for FileWarning {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (path, problem) = match self {
            Self::DatabaseReadable(path) => (path, DATABASE),
            Self::DirectoryOpen(path) => (path, DIRECTORY),
            Self::KeyReadable(path) => (path, KEY),
            Self::KeyBesideDatabase(path) => (path, BESIDE),
        };
        write!(formatter, "{problem}: {}", path.display())
    }
}

pub(super) async fn inspect(database: &Path, key: &Path) -> io::Result<Vec<FileWarning>> {
    let directory = directory_of(&tokio::fs::canonicalize(database).await?);
    let beside = directory_of(&tokio::fs::canonicalize(key).await?) == directory;
    let found = [
        open_to_others(database, FileWarning::DatabaseReadable).await?,
        open_to_others(&directory, FileWarning::DirectoryOpen).await?,
        open_to_others(key, FileWarning::KeyReadable).await?,
        beside.then(|| FileWarning::KeyBesideDatabase(key.to_owned())),
    ];
    Ok(found.into_iter().flatten().collect())
}

/// The `warning` about `path` if others can access it.
async fn open_to_others(
    path: &Path,
    warning: fn(PathBuf) -> FileWarning,
) -> io::Result<Option<FileWarning>> {
    let open = readable_by_others(path).await?;
    Ok(open.then(|| warning(path.to_owned())))
}

fn directory_of(file: &Path) -> PathBuf {
    let mut directory = file.to_owned();
    directory.pop();
    directory
}
