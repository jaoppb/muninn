//! Months on SQLite: the read model, its tables and the query.

mod accounts;
mod banks;
mod cards;
mod dated;
mod entries;
mod interest;
mod methods;
mod payments;
mod query;
mod read_model;
mod refunds;
mod tags;
mod totals;
mod transfers;

use muninn_core::event_store::Cause;
use muninn_shared::store::Store;
use muninn_shared::store::migrations::{Migration, SliceMigrations};

pub use read_model::MonthsReadModel;

use crate::application::{Busy, PortError};

/// The slice's tables.
pub const MIGRATIONS: SliceMigrations = SliceMigrations::new(
    "reports",
    &[
        Migration::new(1, include_str!("0001_months.sql")),
        Migration::new(2, include_str!("0002_transfers.sql")),
        Migration::new(3, include_str!("0003_icons.sql")),
        Migration::new(4, include_str!("0004_cards.sql")),
        Migration::new(5, include_str!("0005_card_payments.sql")),
        Migration::new(6, include_str!("0006_card_due.sql")),
        Migration::new(7, include_str!("0007_month_details.sql")),
        Migration::new(8, include_str!("0008_card_icons.sql")),
        Migration::new(9, include_str!("0009_card_banks.sql")),
        Migration::new(10, include_str!("0010_colors.sql")),
        Migration::new(11, include_str!("0011_archived_at.sql")),
        Migration::new(12, include_str!("0012_refunds.sql")),
    ],
);

/// Months in the database of the event store.
#[derive(Debug, Clone)]
pub struct SqliteMonths(Store);

impl SqliteMonths {
    /// Over `store`, which must have [`MIGRATIONS`] and [`MonthsReadModel`].
    #[must_use]
    pub const fn new(store: Store) -> Self {
        Self(store)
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
