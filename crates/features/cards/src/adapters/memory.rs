//! The in-memory fake of [`Cards`]: queries fold the in-memory events.

use std::cmp::Reverse;
use std::collections::HashMap;
use std::fmt;
use std::future::{Future, ready};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use muninn_core::calendar::Instant;
use muninn_core::event_store::{
    Aggregate as _, AppendError, Cause, EventStream as _, ExpectedVersion, LoadError, LoadedStream,
    NonEmpty, StreamRef, StreamWrite,
};
use muninn_core::ids::UserId;
use muninn_shared::store::events::MemoryEventStream;

pub use super::memory_banks::MemoryCardBanks;
use super::memory_ledgers::MemoryLedgers;
use crate::application::{CardChange, Cards, PageQuery, PortError, WriteError};
use crate::domain::{
    CardDetails, CardEvent, CardKey, CardProfile, CreditCard, CreditCardId, CycleChange,
    CycleHistory,
};

/// Cards in memory. Clones share them.
#[derive(Clone, Default)]
pub struct MemoryCards {
    events: MemoryEventStream<CreditCard>,
    registered: Arc<Mutex<Vec<CardKey>>>,
    history: Arc<Mutex<History>>,
    ledgers: MemoryLedgers,
}

/// What the events say that folding them does not keep: when.
#[derive(Default)]
struct History {
    cycles: Vec<Recorded>,
    archived: HashMap<CreditCardId, Instant>,
}

/// The days of one card from a day on.
#[derive(Debug, Clone, Copy)]
struct Recorded {
    card_id: CreditCardId,
    change: CycleChange,
}

impl fmt::Debug for MemoryCards {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("MemoryCards")
    }
}

fn failed(error: impl Into<Cause>) -> PortError {
    PortError::Failed(error.into())
}

fn profile(
    key: CardKey,
    stream: LoadedStream<CreditCard>,
) -> Result<Option<CardProfile>, PortError> {
    let version = stream.version();
    let events = stream.into_events();
    let card = CreditCard::fold(&events).map_err(failed)?;
    Ok(card.map(|card| CardProfile::new(key, card, version)))
}

/// The values an event gives the card, none for an archival.
const fn stated(event: &CardEvent) -> Option<&CardDetails> {
    match event {
        CardEvent::Registered(registration) => Some(registration.details()),
        CardEvent::Edited(revision) => Some(revision.details()),
        CardEvent::Archived
        | CardEvent::IconChanged(_)
        | CardEvent::ColorChanged(_)
        | CardEvent::InstallmentRefundChanged(_) => None,
    }
}

/// The days `change` gives its card, none for an archival.
fn recorded(change: &CardChange) -> Option<Recorded> {
    let details = stated(change.event())?;
    let happened = change.context().occurred_at();
    let set_on = match change.event() {
        CardEvent::Edited(revision) => revision.day(happened),
        _ => happened.utc_date(),
    };
    let card_id = change.key().card_id();
    let change = CycleChange::new(set_on, details.cycle());
    Some(Recorded { card_id, change })
}

impl MemoryCards {
    pub(super) const fn ledgers(&self) -> &MemoryLedgers {
        &self.ledgers
    }

    fn registered(&self) -> MutexGuard<'_, Vec<CardKey>> {
        self.registered
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn history(&self) -> MutexGuard<'_, History> {
        self.history.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Notes the closing day a stored event gives the card, and when it was archived.
    fn note(&self, change: &CardChange) {
        let card_id = change.key().card_id();
        let happened = change.context().occurred_at();
        let mut history = self.history();
        history.cycles.extend(recorded(change));
        let before = history.archived.remove(&card_id);
        let since = change.event().archival(before, happened);
        history.archived.extend(since.map(|since| (card_id, since)));
    }

    async fn folded(&self, key: CardKey) -> Result<Option<CardProfile>, PortError> {
        let stream = StreamRef::new(key.owner(), key.card_id());
        let found = match self.events.load(stream).await {
            Err(LoadError::NotFound) => Ok(None),
            other => other
                .map_err(failed)
                .and_then(|stream| profile(key, stream)),
        }?;
        let since = self.history().archived.get(&key.card_id()).copied();
        Ok(found.map(|found| found.since(since)))
    }
}

fn refused(change: &CardChange, error: AppendError) -> WriteError {
    let new = change.expected() == ExpectedVersion::NoStream;
    match error {
        AppendError::VersionConflict { .. } | AppendError::NotFound if new => WriteError::IdTaken,
        AppendError::VersionConflict { .. } => WriteError::Stale,
        other => failed(other).into(),
    }
}

async fn folded_each(
    cards: &MemoryCards,
    keys: Vec<CardKey>,
) -> Result<Vec<CardProfile>, PortError> {
    let mut found = Vec::new();
    for key in keys {
        found.extend(cards.folded(key).await?);
    }
    Ok(found)
}

impl Cards for MemoryCards {
    async fn by_id(&self, card_id: CreditCardId) -> Result<Option<CardProfile>, PortError> {
        let key = self
            .registered()
            .iter()
            .find(|key| key.card_id() == card_id)
            .copied();
        match key {
            Some(key) => self.folded(key).await,
            None => Ok(None),
        }
    }

    async fn list(&self, owner: UserId, query: PageQuery) -> Result<Vec<CardProfile>, PortError> {
        let mut keys = self.registered().clone();
        let after = query.cursor();
        keys.retain(|key| key.owner() == owner);
        keys.retain(|key| after.is_none_or(|last| key.card_id() < last));
        keys.sort_by_key(|key| Reverse(key.card_id()));
        keys.truncate(usize::try_from(query.reach()).unwrap_or(usize::MAX));
        folded_each(self, keys).await
    }

    fn cycles(
        &self,
        card_id: CreditCardId,
    ) -> impl Future<Output = Result<CycleHistory, PortError>> + Send {
        let every = self.history().cycles.clone().into_iter();
        let own = every.filter(|found| found.card_id == card_id);
        ready(Ok(CycleHistory::new(
            own.map(|found| found.change).collect(),
        )))
    }

    async fn write(&self, change: CardChange) -> Result<(), WriteError> {
        let key = change.key();
        let new = change.expected() == ExpectedVersion::NoStream;
        let events = NonEmpty::new(change.event().clone());
        let write = StreamWrite::new(change.expected(), events, change.context());
        let stream = StreamRef::new(key.owner(), key.card_id());
        let appended = self.events.append(stream, write).await;
        appended.map_err(|error| refused(&change, error))?;
        self.note(&change);
        new.then(|| self.registered().push(key));
        Ok(())
    }
}
