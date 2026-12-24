//! The in-memory fake of [`Banks`]: queries fold the in-memory events.

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use muninn_core::calendar::Instant;
use muninn_core::event_store::{
    Aggregate as _, AppendError, Cause, EventStream as _, ExpectedVersion, LoadError, LoadedStream,
    NonEmpty, StreamRef, StreamWrite,
};
use muninn_core::ids::UserId;
use muninn_shared::store::events::MemoryEventStream;

use crate::application::{BankChange, Banks, PageQuery, PortError, WriteError};
use crate::domain::{Bank, BankEvent, BankId, BankKey, BankName, BankProfile, NameKey};

/// Banks in memory. Clones share them.
#[derive(Clone, Default)]
pub struct MemoryBanks {
    events: MemoryEventStream<Bank>,
    created: Arc<Mutex<Vec<BankKey>>>,
    writer: Arc<tokio::sync::Mutex<()>>,
    archived: Arc<Mutex<HashMap<BankId, Instant>>>,
}

impl fmt::Debug for MemoryBanks {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("MemoryBanks")
    }
}

fn failed(error: impl Into<Cause>) -> PortError {
    PortError::Failed(error.into())
}

fn profile(key: BankKey, stream: LoadedStream<Bank>) -> Result<Option<BankProfile>, PortError> {
    let version = stream.version();
    let events = stream.into_events();
    let bank = Bank::fold(&events).map_err(failed)?;
    Ok(bank.map(|bank| BankProfile::new(key, bank, version)))
}

/// The name an event gives the bank.
const fn named_by(event: &BankEvent) -> Option<&BankName> {
    match event {
        BankEvent::Created(details) => Some(details.label().name()),
        BankEvent::Renamed(name) => Some(name),
        BankEvent::Archived
        | BankEvent::Unarchived
        | BankEvent::IconChanged(_)
        | BankEvent::ColorChanged(_) => None,
    }
}

fn refused(change: &BankChange, error: AppendError) -> WriteError {
    let new = change.expected() == ExpectedVersion::NoStream;
    match error {
        AppendError::VersionConflict { .. } | AppendError::NotFound if new => WriteError::IdTaken,
        AppendError::VersionConflict { .. } => WriteError::Stale,
        other => failed(other).into(),
    }
}

/// Whether `bank` is one the query shows.
fn shown(query: &PageQuery, bank: &BankProfile) -> bool {
    let key = bank.name().key();
    let search = query.search();
    query.filter().admits(bank.state())
        && search.is_none_or(|part| key.as_str().contains(part.as_str()))
}

/// What of `banks` comes after the cursor, A to Z.
fn page(mut banks: Vec<BankProfile>, query: &PageQuery) -> Vec<BankProfile> {
    banks.sort_by_key(|bank| bank.name().key());
    let cursor = query.cursor();
    let held = banks
        .iter()
        .find(|bank| Some(bank.key().bank_id()) == cursor);
    let last = held.map(|bank| bank.name().key());
    let unmatched = cursor.is_some() && last.is_none();
    banks.retain(|_| !unmatched);
    banks.retain(|bank| last.as_ref().is_none_or(|last| bank.name().key() > *last));
    banks.retain(|bank| shown(query, bank));
    banks.truncate(usize::try_from(query.reach()).unwrap_or(usize::MAX));
    banks
}

impl MemoryBanks {
    fn created(&self) -> MutexGuard<'_, Vec<BankKey>> {
        self.created.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn archived(&self) -> MutexGuard<'_, HashMap<BankId, Instant>> {
        self.archived.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps the time of the archiving, which the folded events do not carry.
    fn stamp(&self, change: &BankChange) {
        let bank_id = change.key().bank_id();
        let mut archived = self.archived();
        let before = archived.remove(&bank_id);
        let at = change.context().occurred_at();
        let since = change.event().archival(before, at);
        archived.extend(since.map(|since| (bank_id, since)));
    }

    async fn folded(&self, key: BankKey) -> Result<Option<BankProfile>, PortError> {
        let stream = StreamRef::new(key.owner(), key.bank_id());
        match self.events.load(stream).await {
            Err(LoadError::NotFound) => Ok(None),
            other => {
                let found = other
                    .map_err(failed)
                    .and_then(|stream| profile(key, stream))?;
                let since = self.archived().get(&key.bank_id()).copied();
                Ok(found.map(|found| found.since(since)))
            }
        }
    }

    async fn name_is_free(&self, change: &BankChange) -> Result<(), WriteError> {
        let asked = named_by(change.event()).map(BankName::key);
        let holder = match asked {
            Some(name) => self.named(change.key().owner(), &name).await?,
            None => None,
        };
        let other = holder.filter(|bank| bank.key() != change.key());
        other.map_or(Ok(()), |_| Err(WriteError::NameTaken))
    }

    /// A taken id is told before a taken name, as on SQLite.
    async fn id_is_free(&self, change: &BankChange) -> Result<(), WriteError> {
        let found = self.by_id(change.key().bank_id()).await?;
        let taken = found.is_some() && change.expected() == ExpectedVersion::NoStream;
        (!taken).then_some(()).ok_or(WriteError::IdTaken)
    }

    async fn append(&self, change: &BankChange) -> Result<(), WriteError> {
        let key = change.key();
        let events = NonEmpty::new(change.event().clone());
        let write = StreamWrite::new(change.expected(), events, change.context());
        let stream = StreamRef::new(key.owner(), key.bank_id());
        let appended = self.events.append(stream, write).await;
        appended.map(drop).map_err(|error| refused(change, error))
    }
}

async fn folded_each(
    banks: &MemoryBanks,
    keys: Vec<BankKey>,
) -> Result<Vec<BankProfile>, PortError> {
    let mut found = Vec::new();
    for key in keys {
        found.extend(banks.folded(key).await?);
    }
    Ok(found)
}

impl Banks for MemoryBanks {
    async fn by_id(&self, bank_id: BankId) -> Result<Option<BankProfile>, PortError> {
        let key = self
            .created()
            .iter()
            .find(|key| key.bank_id() == bank_id)
            .copied();
        match key {
            Some(key) => self.folded(key).await,
            None => Ok(None),
        }
    }

    async fn named(&self, owner: UserId, name: &NameKey) -> Result<Option<BankProfile>, PortError> {
        let banks = self.held(owner).await?;
        Ok(banks.into_iter().find(|bank| bank.name().key() == *name))
    }

    async fn held(&self, owner: UserId) -> Result<Vec<BankProfile>, PortError> {
        let mut keys = self.created().clone();
        keys.retain(|key| key.owner() == owner);
        folded_each(self, keys).await
    }

    async fn list(&self, owner: UserId, query: PageQuery) -> Result<Vec<BankProfile>, PortError> {
        Ok(page(self.held(owner).await?, &query))
    }

    async fn write(&self, change: BankChange) -> Result<(), WriteError> {
        let writing = self.writer.lock().await;
        self.id_is_free(&change).await?;
        self.name_is_free(&change).await?;
        self.append(&change).await?;
        self.stamp(&change);
        let new = change.expected() == ExpectedVersion::NoStream;
        new.then(|| self.created().push(change.key()));
        drop(writing);
        Ok(())
    }
}
