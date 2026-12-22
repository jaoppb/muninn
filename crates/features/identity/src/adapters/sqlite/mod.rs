//! Identity on SQLite: the event codec, the read model, the slice's tables and its repository.

mod codec;
mod read_model;
mod sessions;
mod users;

use muninn_core::event_store::Cause;
use muninn_shared::store::migrations::{Migration, SliceMigrations};
use muninn_shared::store::{Store, StoreError};

pub use codec::UserCodec;
pub use read_model::UsersReadModel;

use crate::application::{Busy, PortError};

/// The slice's tables.
pub const MIGRATIONS: SliceMigrations = SliceMigrations::new(
    "identity",
    &[
        Migration::new(1, include_str!("0001_identity.sql")),
        Migration::new(2, include_str!("0002_session_csrf.sql")),
    ],
);

/// Users and sessions in the database of the event store.
#[derive(Debug, Clone)]
pub struct SqliteIdentity(Store);

impl SqliteIdentity {
    /// Over `store`, which must have [`MIGRATIONS`] and [`UsersReadModel`].
    #[must_use]
    pub const fn new(store: Store) -> Self {
        Self(store)
    }

    const fn store(&self) -> &Store {
        &self.0
    }
}

/// A column that does not hold what the adapter wrote.
fn invalid(column: usize, error: impl Into<Cause>) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(column, rusqlite::types::Type::Text, error.into())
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

fn store_error(error: StoreError) -> PortError {
    port_error(error)
}
