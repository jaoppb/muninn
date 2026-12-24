//! Cards on SQLite: the event codec, the read model, its table and the repository.

mod cards;
mod codec;
mod color_codec;
mod cycles;
mod ledger_codec;
mod ledgers;
mod payments;
mod read_model;
mod refund_codec;

use muninn_core::event_store::Cause;
use muninn_shared::store::Store;
use muninn_shared::store::migrations::{Migration, SliceMigrations};

pub use codec::{CardCodec, EVENT_TYPES};
pub use ledger_codec::{LEDGER_EVENT_TYPES, LedgerCodec};
pub use payments::PaymentsReadModel;
pub use read_model::CardsReadModel;

use crate::application::{Busy, PortError};

/// The slice's tables.
pub const MIGRATIONS: SliceMigrations = SliceMigrations::new(
    "cards",
    &[
        Migration::new(1, include_str!("0001_credit_cards.sql")),
        Migration::new(2, include_str!("0002_cycles.sql")),
        Migration::new(3, include_str!("0003_statements.sql")),
        Migration::new(4, include_str!("0004_card_icons.sql")),
        Migration::new(5, include_str!("0005_card_banks.sql")),
        Migration::new(6, include_str!("0006_card_colors.sql")),
        Migration::new(7, include_str!("0007_card_archived_at.sql")),
        Migration::new(8, include_str!("0008_card_installment_refund.sql")),
    ],
);

/// Cards in the database of the event store.
#[derive(Debug, Clone)]
pub struct SqliteCards(Store);

impl SqliteCards {
    /// Over `store`, which must have [`MIGRATIONS`], [`CardsReadModel`] and
    /// [`PaymentsReadModel`].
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
