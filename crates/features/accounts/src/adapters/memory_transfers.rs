//! The in-memory fake of [`Transfers`]: queries fold the in-memory events.

use std::cmp::Reverse;
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use muninn_core::calendar::Instant;
use muninn_core::event_store::{
    Aggregate as _, AppendError, Cause, EventStream as _, ExpectedVersion, LoadError, LoadedStream,
    NonEmpty, StreamRef, StreamWrite,
};
use muninn_core::ids::UserId;
use muninn_core::money::Money;
use muninn_shared::store::events::MemoryEventStream;

use crate::application::{
    Criteria, MovementWindow, Movements, PortError, TransferChange, TransferPosition,
    TransferQuery, Transfers, WriteError,
};
use crate::domain::{
    SearchKey, Transfer, TransferEvent, TransferId, TransferKey, TransferProfile, TransferState,
};

/// Transfers in memory. Clones share them.
#[derive(Clone, Default)]
pub struct MemoryTransfers {
    events: MemoryEventStream<Transfer>,
    registered: Arc<Mutex<Vec<TransferKey>>>,
    voided: Arc<Mutex<HashMap<TransferId, Instant>>>,
}

impl fmt::Debug for MemoryTransfers {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("MemoryTransfers")
    }
}

fn failed(error: impl Into<Cause>) -> PortError {
    PortError::Failed(error.into())
}

fn profile(
    key: TransferKey,
    stream: LoadedStream<Transfer>,
) -> Result<Option<TransferProfile>, PortError> {
    let version = stream.version();
    let events = stream.into_events();
    let transfer = Transfer::fold(&events).map_err(failed)?;
    Ok(transfer.map(|transfer| TransferProfile::new(key, transfer, version)))
}

fn matches(found: &TransferProfile, criteria: &Criteria) -> bool {
    let transfer = found.transfer();
    let details = transfer.details();
    let note = details.annotation().note();
    let key = note.and_then(|note| SearchKey::parse(note.as_str()));
    let searched = criteria
        .search()
        .is_none_or(|wanted| key.is_some_and(|key| key.as_str().contains(wanted.as_str())));
    searched
        && criteria.state().admits(transfer.state())
        && criteria.period().admits(details.movement().date())
        && criteria.accounts_and_tags().admits(details)
}

/// What `window` says `found` moved: nothing unless it touches its account in its days.
fn moved(found: &TransferProfile, window: MovementWindow) -> i64 {
    let movement = found.transfer().details().movement();
    let money = movement.amount().money();
    let account = window.key().account_id();
    let counts = found.transfer().state() == TransferState::Active
        && movement.date() >= window.from()
        && money.currency() == window.currency();
    let route = movement.route();
    match (
        counts,
        route.destination() == account,
        route.source() == account,
    ) {
        (true, true, _) => money.minor_units(),
        (true, _, true) => money.minor_units().saturating_neg(),
        _ => 0,
    }
}

impl MemoryTransfers {
    fn registered(&self) -> MutexGuard<'_, Vec<TransferKey>> {
        self.registered
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn voided(&self) -> MutexGuard<'_, HashMap<TransferId, Instant>> {
        self.voided.lock().unwrap_or_else(PoisonError::into_inner)
    }

    async fn folded(&self, key: TransferKey) -> Result<Option<TransferProfile>, PortError> {
        let stream = StreamRef::new(key.owner(), key.transfer_id());
        let found = match self.events.load(stream).await {
            Err(LoadError::NotFound) => return Ok(None),
            other => other.map_err(failed)?,
        };
        let since = self.voided().get(&key.transfer_id()).copied();
        Ok(profile(key, found)?.map(|found| found.since(since)))
    }

    async fn owned(&self, owner: UserId) -> Result<Vec<TransferProfile>, PortError> {
        let mut keys = self.registered().clone();
        keys.retain(|key| key.owner() == owner);
        folded_each(self, keys).await
    }
}

async fn folded_each(
    transfers: &MemoryTransfers,
    keys: Vec<TransferKey>,
) -> Result<Vec<TransferProfile>, PortError> {
    let mut found = Vec::new();
    for key in keys {
        found.extend(transfers.folded(key).await?);
    }
    Ok(found)
}

fn refused(change: &TransferChange, error: AppendError) -> WriteError {
    let new = change.expected() == ExpectedVersion::NoStream;
    match error {
        AppendError::VersionConflict { .. } | AppendError::NotFound if new => WriteError::IdTaken,
        AppendError::VersionConflict { .. } => WriteError::Stale,
        other => failed(other).into(),
    }
}

impl Transfers for MemoryTransfers {
    async fn by_id(&self, transfer_id: TransferId) -> Result<Option<TransferProfile>, PortError> {
        let key = self
            .registered()
            .iter()
            .find(|key| key.transfer_id() == transfer_id)
            .copied();
        match key {
            Some(key) => self.folded(key).await,
            None => Ok(None),
        }
    }

    async fn list(&self, query: TransferQuery) -> Result<Vec<TransferProfile>, PortError> {
        let mut found = self.owned(query.owner()).await?;
        found.retain(|transfer| matches(transfer, query.criteria()));
        let after = query.cursor();
        found.retain(|one| after.is_none_or(|last| TransferPosition::holding(one) < last));
        found.sort_by_key(|one| Reverse(TransferPosition::holding(one)));
        found.truncate(usize::try_from(query.reach()).unwrap_or(usize::MAX));
        Ok(found)
    }

    async fn write(&self, change: TransferChange) -> Result<(), WriteError> {
        let key = change.key();
        let new = change.expected() == ExpectedVersion::NoStream;
        let events = NonEmpty::new(change.event().clone());
        let write = StreamWrite::new(change.expected(), events, change.context());
        let stream = StreamRef::new(key.owner(), key.transfer_id());
        let appended = self.events.append(stream, write).await;
        appended.map_err(|error| refused(&change, error))?;
        let voided = matches!(change.event(), TransferEvent::Voided);
        let since = voided.then(|| (key.transfer_id(), change.context().occurred_at()));
        self.voided().extend(since);
        new.then(|| self.registered().push(key));
        Ok(())
    }
}

impl Movements for MemoryTransfers {
    async fn net(&self, window: MovementWindow) -> Result<Money, PortError> {
        let found = self.owned(window.key().owner()).await?;
        let total = found.iter().map(|one| moved(one, window)).sum();
        Ok(Money::new(total, window.currency()))
    }
}
