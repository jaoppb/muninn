//! [`RefundRepository`] over the read model and the event stream.

use muninn_core::event_store::{
    AppendError, AtomicAppend as _, AtomicError, EventStream as _, NonEmpty, StreamRef, StreamWrite,
};

use super::codec::RefundCodec;
use super::row::{of_purchase, purchase_of};
use crate::adapters::atomic::{Unwritten, unwritten};
use crate::adapters::sqlite::{SqliteEntries, SqliteEntryKind, port_error};
use crate::application::{
    PortError, RefundChange, RefundRepository, RefundStream, Together, WriteError,
};
use crate::domain::{EntryKey, RefundId, Refunds};

fn refused(error: AppendError) -> WriteError {
    match error {
        AppendError::VersionConflict { .. } => WriteError::Stale,
        other => port_error(other).into(),
    }
}

fn unwritten_as(error: AtomicError) -> WriteError {
    match unwritten(error) {
        Unwritten::Own(error) => refused(error),
        Unwritten::Moved => WriteError::Moved,
        Unwritten::Store(cause) => port_error(cause).into(),
    }
}

impl<K: SqliteEntryKind> RefundRepository for SqliteEntries<K> {
    async fn refunds(&self, purchase: EntryKey) -> Result<RefundStream, PortError> {
        let found = self
            .store()
            .call(move |connection| of_purchase(connection, purchase));
        found.await.map_err(port_error)
    }

    async fn purchase_of(&self, refund_id: RefundId) -> Result<Option<EntryKey>, PortError> {
        let found = self
            .store()
            .call(move |connection| purchase_of(connection, refund_id));
        found.await.map_err(port_error)
    }

    async fn record(&self, change: RefundChange, with: Together) -> Result<(), WriteError> {
        let purchase = change.purchase();
        let events = NonEmpty::new(change.event().clone());
        let write = StreamWrite::new(change.expected(), events, change.context());
        let stream = StreamRef::new(purchase.owner(), purchase.entry_id());
        let refunds = self.store().events::<Refunds, _>(RefundCodec);
        let staged = refunds.stage(stream, write).map_err(refused)?;
        let appended = self.store().append(with.after(staged)).await;
        appended.map(drop).map_err(unwritten_as)
    }
}
