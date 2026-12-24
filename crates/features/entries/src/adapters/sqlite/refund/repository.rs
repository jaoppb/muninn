//! [`RefundRepository`] over the read model and the event stream.

use muninn_core::event_store::{
    AppendError, EventStream as _, NonEmpty, StreamRef, StreamWrite,
};

use super::codec::RefundCodec;
use super::row::{of_purchase, purchase_of};
use crate::adapters::sqlite::{SqliteEntries, SqliteEntryKind, port_error};
use crate::application::{
    PortError, RefundChange, RefundRepository, RefundStream, WriteError,
};
use crate::domain::{EntryKey, RefundId, Refunds};

fn refused(error: AppendError) -> WriteError {
    match error {
        AppendError::VersionConflict { .. } => WriteError::Stale,
        other => port_error(other).into(),
    }
}

impl<K: SqliteEntryKind> RefundRepository for SqliteEntries<K> {
    async fn refunds(&self, purchase: EntryKey) -> Result<RefundStream, PortError> {
        let found = self
            .store
            .call(move |connection| of_purchase(connection, purchase));
        let (refunds, version) = found.await.map_err(port_error)?;
        Ok(RefundStream::new(refunds, version))
    }

    async fn purchase_of(&self, refund_id: RefundId) -> Result<Option<EntryKey>, PortError> {
        let found = self
            .store
            .call(move |connection| purchase_of(connection, refund_id));
        found.await.map_err(port_error)
    }

    async fn record(&self, change: RefundChange) -> Result<(), WriteError> {
        let purchase = change.purchase();
        let events = NonEmpty::new(change.event().clone());
        let write = StreamWrite::new(change.expected(), events, change.context());
        let stream = StreamRef::new(purchase.owner(), purchase.entry_id());
        let refunds = self.store.events::<Refunds, _>(RefundCodec);
        let appended = refunds.append(stream, write).await;
        appended.map(drop).map_err(refused)
    }
}
