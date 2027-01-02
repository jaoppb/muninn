//! The refunds of the in-memory entries, folded from their events.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use muninn_core::event_store::{
    Aggregate as _, AppendError, AtomicAppend as _, AtomicError, EventStream as _, LoadError,
    NonEmpty, StreamRef, StreamWrite,
};
use muninn_shared::store::events::{MemoryEventStream, MemoryStore};

use super::atomic::{Unwritten, unwritten};
use crate::application::{PortError, RefundChange, RefundStream, Together, VoidTimes, WriteError};
use crate::domain::{EntryKey, RefundEvent, RefundId, Refunds};

type Purchases = Arc<Mutex<HashMap<RefundId, EntryKey>>>;

/// Refunds in memory. Clones share them.
#[derive(Clone)]
pub(super) struct MemoryRefunds {
    events: MemoryEventStream<Refunds>,
    purchases: Purchases,
    voided: Arc<Mutex<VoidTimes>>,
}

fn failed(error: impl Into<muninn_core::event_store::Cause>) -> PortError {
    PortError::Failed(error.into())
}

fn unwritten_as(error: AtomicError) -> WriteError {
    match unwritten(error) {
        Unwritten::Own(error) => refused(error),
        Unwritten::Moved => WriteError::Moved,
        Unwritten::Store(cause) => PortError::Failed(cause).into(),
    }
}

fn refused(error: AppendError) -> WriteError {
    match error {
        AppendError::VersionConflict { .. } => WriteError::Stale,
        other => failed(other).into(),
    }
}

impl MemoryRefunds {
    pub(super) fn within(store: &MemoryStore) -> Self {
        Self {
            events: store.events(),
            purchases: Arc::default(),
            voided: Arc::default(),
        }
    }

    fn purchases(&self) -> MutexGuard<'_, HashMap<RefundId, EntryKey>> {
        self.purchases
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn voided(&self) -> MutexGuard<'_, VoidTimes> {
        self.voided.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn purchase_of(&self, refund_id: RefundId) -> Option<EntryKey> {
        self.purchases().get(&refund_id).copied()
    }

    pub(super) async fn stream_of(&self, purchase: EntryKey) -> Result<RefundStream, PortError> {
        let stream = StreamRef::new(purchase.owner(), purchase.entry_id());
        let loaded = match self.events.load(stream).await {
            Err(LoadError::NotFound) => return Ok(RefundStream::default()),
            other => other.map_err(failed)?,
        };
        let version = loaded.version();
        let folded = Refunds::fold(&loaded.into_events()).map_err(failed)?;
        let found = RefundStream::new(folded.unwrap_or_default(), Some(version));
        Ok(found.voided_at(self.voided().clone()))
    }

    pub(super) async fn record(
        &self,
        change: RefundChange,
        with: Together,
    ) -> Result<(), WriteError> {
        let purchase = change.purchase();
        let events = NonEmpty::new(change.event().clone());
        let write = StreamWrite::new(change.expected(), events, change.context());
        let stream = StreamRef::new(purchase.owner(), purchase.entry_id());
        let staged = self.events.stage(stream, write).map_err(refused)?;
        let appended = self.events.store().append(with.after(staged)).await;
        appended.map_err(unwritten_as)?;
        self.voided().observe(change.event(), change.context());
        let registered = registered(change.event()).map(|refund| (refund, purchase));
        self.purchases().extend(registered);
        Ok(())
    }
}

/// The refund an event brings into being.
const fn registered(event: &RefundEvent) -> Option<RefundId> {
    match event {
        RefundEvent::Registered(registration) => Some(registration.refund_id()),
        RefundEvent::Amended(..) | RefundEvent::Voided(_) => None,
    }
}
