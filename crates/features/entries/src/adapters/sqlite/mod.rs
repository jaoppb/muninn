//! Items and entries on SQLite: the event codecs, the read models, their tables and the
//! repositories.

mod brands;
mod codec;
mod entry;
mod interest;
mod items;
mod kinds;
mod read_model;
mod refund;

use std::marker::PhantomData;

use muninn_core::event_store::Cause;
use muninn_shared::store::Store;
use muninn_shared::store::migrations::{Migration, SliceMigrations};

pub use entry::{
    EntriesReadModel, ExpenseCodec, ExpensesReadModel, IncomeCodec, IncomesReadModel,
    SqliteCardCharges, SqliteEntries, SqliteEntryKind, SqliteExpenses, SqliteFlows, SqliteIncomes,
    SqliteListing,
};
pub use interest::{INTEREST_TAG_CHOSEN, InterestCodec, SqliteInterest};
pub use kinds::{
    PlaceCodec, PlacesReadModel, SourceCodec, SourcesReadModel, SqliteKind, TagCodec, TagsReadModel,
};
pub use refund::{REFUND_TYPES, RefundCodec, RefundsReadModel};

use crate::application::{Busy, PortError};
use crate::domain::{PlaceKind, SourceKind, TagKind};

/// The slice's tables.
pub const MIGRATIONS: SliceMigrations = SliceMigrations::new(
    "entries",
    &[
        Migration::new(1, include_str!("0001_tags.sql")),
        Migration::new(2, include_str!("0002_places_and_sources.sql")),
        Migration::new(3, include_str!("0003_entries.sql")),
        Migration::new(4, include_str!("0004_entry_search.sql")),
        Migration::new(5, include_str!("0005_entry_method.sql")),
        Migration::new(6, include_str!("0006_item_icons.sql")),
        Migration::new(7, include_str!("0007_entry_card.sql")),
        Migration::new(8, include_str!("0008_entry_installments.sql")),
        Migration::new(9, include_str!("0009_item_colors.sql")),
        Migration::new(10, include_str!("0010_item_archived_at.sql")),
        Migration::new(11, include_str!("0011_refunds.sql")),
        Migration::new(12, include_str!("0012_voided_at.sql")),
        Migration::new(13, include_str!("0013_entry_payroll.sql")),
    ],
);

/// Items of one kind in the database of the event store.
#[derive(Debug, Clone)]
pub struct SqliteItems<K> {
    store: Store,
    kind: PhantomData<K>,
}

/// Tags in the database.
pub type SqliteTags = SqliteItems<TagKind>;
/// Places in the database.
pub type SqlitePlaces = SqliteItems<PlaceKind>;
/// Sources in the database.
pub type SqliteSources = SqliteItems<SourceKind>;

impl<K: SqliteKind> SqliteItems<K> {
    /// Over `store`, which must have [`MIGRATIONS`] and the read model of the kind.
    #[must_use]
    pub const fn new(store: Store) -> Self {
        Self {
            store,
            kind: PhantomData,
        }
    }

    const fn store(&self) -> &Store {
        &self.store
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
