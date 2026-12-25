//! [`Transfers`] over the read model and the event stream, and what the transfers moved.

use muninn_core::event_store::{
    AppendError, EventStream as _, ExpectedVersion, NonEmpty, StreamRef, StreamWrite,
};
use muninn_core::money::Money;
use muninn_shared::store::Store;
use rusqlite::{Connection, OptionalExtension as _, params};

use super::transfer_row::{SELECT, profile};
use super::{TransferCodec, listing, port_error};
use crate::application::{
    MovementWindow, Movements, PortError, TransferChange, TransferQuery, Transfers, WriteError,
};
use crate::domain::{Transfer, TransferId, TransferProfile};

/// Transfers in the database of the event store.
#[derive(Debug, Clone)]
pub struct SqliteTransfers(Store);

impl SqliteTransfers {
    /// Over `store`, which must have the slice's migrations and read models.
    #[must_use]
    pub const fn new(store: Store) -> Self {
        Self(store)
    }

    async fn read<T: Send + 'static>(
        &self,
        job: impl FnOnce(&Connection) -> rusqlite::Result<T> + Send + 'static,
    ) -> Result<T, PortError> {
        let done = self.0.call(move |connection| job(connection));
        done.await.map_err(port_error)
    }
}

fn select(
    connection: &Connection,
    transfer_id: TransferId,
) -> rusqlite::Result<Option<TransferProfile>> {
    let query = format!("{SELECT} WHERE transfer_id = ?1");
    let found = connection.query_row(&query, [transfer_id.to_string()], profile);
    found.optional()
}

const NET: &str = "SELECT COALESCE(SUM(CASE destination_account_id WHEN ?2 THEN minor_units
        ELSE -minor_units END), 0)
    FROM accounts_transfers
    WHERE owner_id = ?1 AND (source_account_id = ?2 OR destination_account_id = ?2)
        AND date >= ?3 AND currency = ?4 AND voided_at IS NULL";

fn net(connection: &Connection, window: MovementWindow) -> rusqlite::Result<i64> {
    let row = params![
        window.key().owner().to_string(),
        window.key().account_id().to_string(),
        window.from().to_string(),
        window.currency().code(),
    ];
    connection.query_row(NET, row, |found| found.get(0))
}

fn refused(expected: ExpectedVersion, error: AppendError) -> WriteError {
    use AppendError::{NotFound, VersionConflict};
    let new = expected == ExpectedVersion::NoStream;
    match error {
        VersionConflict { .. } | NotFound if new => WriteError::IdTaken,
        VersionConflict { .. } => WriteError::Stale,
        other => port_error(other).into(),
    }
}

impl Transfers for SqliteTransfers {
    async fn by_id(&self, transfer_id: TransferId) -> Result<Option<TransferProfile>, PortError> {
        self.read(move |connection| select(connection, transfer_id))
            .await
    }

    async fn list(&self, query: TransferQuery) -> Result<Vec<TransferProfile>, PortError> {
        self.read(move |connection| listing::select(connection, &query))
            .await
    }

    async fn write(&self, change: TransferChange) -> Result<(), WriteError> {
        let key = change.key();
        let events = NonEmpty::new(change.event().clone());
        let write = StreamWrite::new(change.expected(), events, change.context());
        let stream = StreamRef::new(key.owner(), key.transfer_id());
        let transfers = self.0.events::<Transfer, _>(TransferCodec);
        let appended = transfers.append(stream, write).await;
        appended
            .map(drop)
            .map_err(|error| refused(change.expected(), error))
    }
}

impl Movements for SqliteTransfers {
    async fn net(&self, window: MovementWindow) -> Result<Money, PortError> {
        let minor_units = self.read(move |connection| net(connection, window));
        Ok(Money::new(minor_units.await?, window.currency()))
    }
}
