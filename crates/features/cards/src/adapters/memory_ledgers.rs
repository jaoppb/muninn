//! The ledgers of [`MemoryCards`]: the in-memory events, folded on each read.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use muninn_core::event_store::{
    AppendError, AtomicAppend as _, AtomicError, AtomicWrite, Cause, EventStream as _, Guard,
    LoadError, NonEmpty, StreamRef, StreamWrite,
};
use muninn_core::money::Money;
use muninn_shared::store::events::MemoryEventStream;

use super::memory::MemoryCards;
use crate::application::{
    AccountPayments, LedgerChange, LedgerStream, Ledgers, PaidQuery, PortError, WriteError,
};
use crate::domain::{CardKey, Ledger, Payment};

/// The ledger streams, and the cards that have one.
#[derive(Clone, Default)]
pub(super) struct MemoryLedgers {
    events: MemoryEventStream<Ledger>,
    started: Arc<Mutex<Vec<CardKey>>>,
}

impl MemoryLedgers {
    fn started(&self) -> MutexGuard<'_, Vec<CardKey>> {
        self.started.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn start(&self, key: CardKey) {
        let mut started = self.started();
        (!started.contains(&key)).then(|| started.push(key));
    }

    async fn load(&self, key: CardKey) -> Result<LedgerStream, PortError> {
        let stream = StreamRef::new(key.owner(), key.card_id());
        let loaded = match self.events.load(stream).await {
            Err(LoadError::NotFound) => return Ok(LedgerStream::default()),
            other => other.map_err(failed)?,
        };
        let version = loaded.version();
        let mut events = loaded.into_events().into_iter();
        let ledger = events.try_fold(Ledger::default(), |ledger, event| ledger.after(&event));
        Ok(LedgerStream::new(ledger.map_err(failed)?, Some(version)))
    }
}

fn failed(error: impl Into<Cause>) -> PortError {
    PortError::Failed(error.into())
}

fn counts(payment: &Payment, query: PaidQuery) -> bool {
    let funding = payment.funding();
    let from_it = funding.account() == query.account();
    let in_time = funding.date() >= query.from();
    let held = payment.settlement().amount().currency() == query.currency();
    from_it && in_time && held
}

fn refused(error: AppendError) -> WriteError {
    match error {
        AppendError::VersionConflict { .. } | AppendError::NotFound => WriteError::Stale,
        other => failed(other).into(),
    }
}

fn unwritten(error: AtomicError) -> WriteError {
    match error {
        AtomicError::Part { error, .. } => refused(error),
        AtomicError::Guard { .. } => WriteError::Moved,
        AtomicError::Storage(cause) => PortError::Failed(cause).into(),
    }
}

impl Ledgers for MemoryCards {
    async fn ledger(&self, key: CardKey) -> Result<LedgerStream, PortError> {
        self.ledgers().load(key).await
    }

    async fn record(&self, change: LedgerChange, relied: Option<Guard>) -> Result<(), WriteError> {
        let key = change.key();
        let events = NonEmpty::new(*change.event());
        let write = StreamWrite::new(change.expected(), events, change.context());
        let stream = StreamRef::new(key.owner(), key.card_id());
        let events = &self.ledgers().events;
        let staged = events.stage(stream, write).map_err(refused)?;
        let write = AtomicWrite::new(staged).guarded(relied);
        events.store().append(write).await.map_err(unwritten)?;
        self.ledgers().start(key);
        Ok(())
    }
}

async fn summed(ledgers: &MemoryLedgers, query: PaidQuery) -> Result<Money, PortError> {
    let mut mine = ledgers.started().clone();
    mine.retain(|key| key.owner() == query.owner());
    let mut sum = Money::new(0, query.currency());
    for key in mine {
        let stream = ledgers.load(key).await?;
        let paid = stream
            .ledger()
            .active()
            .filter(|found| counts(found, query));
        let mut amounts = paid.map(|found| found.settlement().amount());
        sum = amounts.try_fold(sum, Money::checked_add).map_err(failed)?;
    }
    Ok(sum)
}

impl AccountPayments for MemoryCards {
    async fn paid_from(&self, query: PaidQuery) -> Result<Money, PortError> {
        summed(self.ledgers(), query).await
    }
}
