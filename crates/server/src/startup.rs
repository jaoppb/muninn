//! Opening the store: for serving, which refuses read models that are behind, and for rebuilding
//! them.

use std::io;

use muninn_shared::config::ServerConfig;
use muninn_shared::store::read_models::{ReadModelError, ReadModels, Rebuilt, Selection};
use muninn_shared::store::{OpenError, Sources, Store, StoreSettings};

/// Why the store cannot be used.
#[derive(Debug, thiserror::Error)]
pub enum StartupError {
    /// The store does not open.
    #[error("cannot open the event store")]
    Open(#[from] OpenError),
    /// The read models cannot be checked or rebuilt.
    #[error("cannot update the read models")]
    ReadModels(#[from] ReadModelError),
    /// Some read models are behind the events.
    #[error("read models are behind: {names}; stop the server and run `{command}`")]
    Behind {
        /// Every one of them.
        names: String,
        /// What rebuilds them.
        command: String,
    },
    /// A rebuild never creates a database: a wrong path would rebuild an empty one.
    #[error("there is no database at MUNINN_DATABASE_PATH")]
    NoDatabase,
    /// The database path cannot be inspected.
    #[error("cannot inspect the database (MUNINN_DATABASE_PATH)")]
    Inspect(#[from] io::Error),
}

/// Opens the database and says what is wrong with its files.
async fn open(server: &ServerConfig, read_models: ReadModels) -> Result<Store, OpenError> {
    let settings = StoreSettings::new(server.database().as_path(), server.master_key())
        .with_read_models(read_models);
    let opened = Store::open(settings, Sources::default()).await?;
    for warning in opened.warnings() {
        tracing::warn!("{warning}");
    }
    Ok(opened.store().clone())
}

/// The store to serve from.
///
/// # Errors
///
/// When it does not open or a read model is behind.
pub async fn store_to_serve(
    server: &ServerConfig,
    read_models: ReadModels,
) -> Result<Store, StartupError> {
    let store = open(server, read_models).await?;
    let behind = store.behind_read_models().await?;
    let target = match behind.as_slice() {
        [] => return Ok(store),
        [only] => only,
        _ => "--all",
    };
    Err(StartupError::Behind {
        command: format!("muninn read-models rebuild {target}"),
        names: behind.join(", "),
    })
}

/// Rebuilds the selected read models of an existing database.
///
/// # Errors
///
/// When there is no database, or the rebuild fails; nothing is changed then.
pub async fn rebuild(
    server: &ServerConfig,
    read_models: ReadModels,
    selection: &Selection,
) -> Result<Rebuilt, StartupError> {
    if !tokio::fs::try_exists(server.database().as_path()).await? {
        return Err(StartupError::NoDatabase);
    }
    let store = open(server, read_models).await?;
    Ok(store.rebuild(selection).await?)
}
