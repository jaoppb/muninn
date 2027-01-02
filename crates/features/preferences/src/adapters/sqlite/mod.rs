//! Preferences on SQLite: the event codec, the read model, its tables and the repository.

mod codec;
mod display;
mod display_codec;
mod display_read_model;
mod preferences;
mod read_model;

use muninn_core::event_store::Cause;
use muninn_shared::store::Store;
use muninn_shared::store::migrations::{Migration, SliceMigrations};

pub use codec::{EVENT_TYPES, PreferenceCodec};
pub use display_codec::{DISPLAY_EVENT_TYPES, DisplayCodec};
pub use display_read_model::DisplayReadModel;
pub use read_model::PreferencesReadModel;

use crate::application::{Busy, PortError};

/// The slice's tables.
pub const MIGRATIONS: SliceMigrations = SliceMigrations::new(
    "preferences",
    &[
        Migration::new(1, include_str!("0001_preferences.sql")),
        Migration::new(2, include_str!("0002_display.sql")),
    ],
);

/// Preferences in the database of the event store.
#[derive(Debug, Clone)]
pub struct SqlitePreferences(Store);

impl SqlitePreferences {
    /// Over `store`, which must have [`MIGRATIONS`] and [`PreferencesReadModel`].
    #[must_use]
    pub const fn new(store: Store) -> Self {
        Self(store)
    }

    const fn store(&self) -> &Store {
        &self.0
    }
}

/// Whether SQLite said another connection holds the database.
fn is_busy(error: &(dyn std::error::Error + 'static)) -> bool {
    let sqlite = error.downcast_ref::<rusqlite::Error>();
    let code = sqlite.and_then(rusqlite::Error::sqlite_error_code);
    matches!(
        code,
        Some(rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked)
    )
}

/// The port error of a failure, temporary when the database was busy.
fn port_error(error: impl Into<Cause>) -> PortError {
    let cause: Cause = error.into();
    let first: &(dyn std::error::Error + 'static) = cause.as_ref();
    let mut chain = std::iter::successors(Some(first), |error| (*error).source());
    if chain.any(is_busy) {
        return PortError::Busy(Busy.into());
    }
    PortError::Failed(cause)
}
