//! Accounts and transfers on SQLite: the event codecs, the read models, their tables and the
//! repositories.

mod accounts;
mod bank_columns;
mod brands;
mod codec;
mod listing;
mod look_codec;
mod read_model;
mod transfer_codec;
mod transfer_read_model;
mod transfer_row;
mod transfers;

use muninn_core::event_store::Cause;
use muninn_shared::store::Store;
use muninn_shared::store::migrations::{Migration, SliceMigrations};

pub use codec::{AccountCodec, EVENT_TYPES};
pub use read_model::AccountsReadModel;
pub use transfer_codec::{TRANSFER_TYPES, TransferCodec};
pub use transfer_read_model::TransfersReadModel;
pub use transfers::SqliteTransfers;

use crate::application::{Busy, PortError};

/// The slice's tables.
pub const MIGRATIONS: SliceMigrations = SliceMigrations::new(
    "accounts",
    &[
        Migration::new(1, include_str!("0001_bank_accounts.sql")),
        Migration::new(2, include_str!("0002_transfers.sql")),
        Migration::new(3, include_str!("0003_account_icons.sql")),
        Migration::new(4, include_str!("0004_account_banks.sql")),
        Migration::new(5, include_str!("0005_account_colors.sql")),
        Migration::new(6, include_str!("0006_account_archived_at.sql")),
        Migration::new(7, include_str!("0007_transfer_voided_at.sql")),
    ],
);

/// Accounts in the database of the event store.
#[derive(Debug, Clone)]
pub struct SqliteAccounts(Store);

impl SqliteAccounts {
    /// Over `store`, which must have [`MIGRATIONS`] and [`AccountsReadModel`].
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
