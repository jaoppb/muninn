//! The port in memory, for tests.

use std::collections::{BTreeSet, HashMap};
use std::future::Future;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use muninn_core::event_store::{EventStream as _, Part, StreamRef, StreamWrite};
use muninn_core::ids::UserId;
use muninn_shared::store::events::{MemoryEventStream, MemoryStore};

use super::stored;
use crate::application::{PageQuery, PortError, RecurrenceWrite, Recurrences, WriteError};
use crate::domain::{Recurrence, RecurrenceId, RecurrenceKey, RecurrenceProfile};

type Index = HashMap<UserId, BTreeSet<RecurrenceId>>;

/// Recurrences that live as long as the value and its clones.
#[derive(Debug, Clone, Default)]
pub struct InMemoryRecurrences {
    streams: MemoryEventStream<Recurrence>,
    index: Arc<Mutex<Index>>,
}

impl InMemoryRecurrences {
    /// The store the streams are in, which appends what [`Recurrences::stage`] gives.
    #[must_use]
    pub const fn store(&self) -> &MemoryStore {
        self.streams.store()
    }

    fn index(&self) -> MutexGuard<'_, Index> {
        self.index.lock().unwrap_or_else(PoisonError::into_inner)
    }

    async fn found(&self, key: RecurrenceKey) -> Result<Option<RecurrenceProfile>, PortError> {
        let stream = StreamRef::new(key.owner(), key.recurrence_id());
        let loaded = self.streams.load(stream).await;
        stored::profile(key, loaded, PortError::Failed)
    }

    fn ids(&self, owner: UserId, query: PageQuery) -> Vec<RecurrenceKey> {
        let reach = usize::try_from(query.reach()).unwrap_or(usize::MAX);
        let index = self.index();
        let mine = index.get(&owner).into_iter().flatten().rev();
        let older = mine.filter(|found| query.cursor().is_none_or(|cursor| **found < cursor));
        let keys = older.map(|found| RecurrenceKey::new(owner, *found));
        let found = keys.take(reach).collect();
        drop(index);
        found
    }

    fn every(&self, owner: UserId) -> Vec<RecurrenceKey> {
        let index = self.index();
        let mine = index.get(&owner).into_iter().flatten();
        let found = mine
            .map(|found| RecurrenceKey::new(owner, *found))
            .collect();
        drop(index);
        found
    }

    async fn append(&self, change: RecurrenceWrite) -> Result<(), WriteError> {
        let key = change.key();
        let stream = StreamRef::new(key.owner(), key.recurrence_id());
        let write = StreamWrite::new(change.expected(), change.events().clone(), change.context());
        let appended = self.streams.append(stream, write).await;
        appended.map_err(|error| stored::refused(change.expected(), error, PortError::Failed))?;
        let mut index = self.index();
        index
            .entry(key.owner())
            .or_default()
            .insert(key.recurrence_id());
        drop(index);
        Ok(())
    }
}

async fn listed(
    book: &InMemoryRecurrences,
    keys: Vec<RecurrenceKey>,
) -> Result<Vec<RecurrenceProfile>, PortError> {
    let mut profiles = Vec::new();
    for key in keys {
        profiles.extend(book.found(key).await?);
    }
    Ok(profiles)
}

impl Recurrences for InMemoryRecurrences {
    fn load(
        &self,
        key: RecurrenceKey,
    ) -> impl Future<Output = Result<Option<RecurrenceProfile>, PortError>> + Send {
        self.found(key)
    }

    fn page(
        &self,
        owner: UserId,
        query: PageQuery,
    ) -> impl Future<Output = Result<Vec<RecurrenceProfile>, PortError>> + Send {
        listed(self, self.ids(owner, query))
    }

    fn all(
        &self,
        owner: UserId,
    ) -> impl Future<Output = Result<Vec<RecurrenceProfile>, PortError>> + Send {
        listed(self, self.every(owner))
    }

    fn write(
        &self,
        change: RecurrenceWrite,
    ) -> impl Future<Output = Result<(), WriteError>> + Send {
        self.append(change)
    }

    fn stage(&self, change: RecurrenceWrite) -> Result<Part, WriteError> {
        let key = change.key();
        let stream = StreamRef::new(key.owner(), key.recurrence_id());
        let write = StreamWrite::new(change.expected(), change.events().clone(), change.context());
        let staged = self.streams.stage(stream, write);
        staged.map_err(|error| stored::refused(change.expected(), error, PortError::Failed))
    }
}
