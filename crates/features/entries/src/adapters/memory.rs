//! The in-memory fake of [`ItemRepository`]: queries fold the in-memory events.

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
use muninn_shared::store::events::{MemoryEventStream, MemoryStore};

use crate::application::{ItemChange, ItemRepository, PageQuery, PortError, WriteError};
use crate::domain::{
    Item, ItemEvent, ItemKey, ItemKind, ItemProfile, Name, NameKey, PlaceKind, SearchKey,
    SourceKind, TagKind,
};

type Archivals<K> = HashMap<<K as ItemKind>::ItemId, Instant>;

/// Items of one kind in memory. Clones share them.
#[derive(Clone)]
pub struct MemoryItems<K: ItemKind> {
    events: MemoryEventStream<Item<K>>,
    created: Arc<Mutex<Vec<ItemKey<K>>>>,
    writer: Arc<tokio::sync::Mutex<()>>,
    archived: Arc<Mutex<Archivals<K>>>,
}

/// Tags in memory.
pub type MemoryTags = MemoryItems<TagKind>;
/// Places in memory.
pub type MemoryPlaces = MemoryItems<PlaceKind>;
/// Sources in memory.
pub type MemorySources = MemoryItems<SourceKind>;

impl<K: ItemKind> Default for MemoryItems<K> {
    fn default() -> Self {
        Self::within(&MemoryStore::default())
    }
}

impl<K: ItemKind> MemoryItems<K> {
    /// Items whose events are in `store`, so that what is written elsewhere in it can rely on
    /// them.
    #[must_use]
    pub fn within(store: &MemoryStore) -> Self {
        Self {
            events: store.events(),
            created: Arc::default(),
            writer: Arc::default(),
            archived: Arc::default(),
        }
    }
}

impl<K: ItemKind> fmt::Debug for MemoryItems<K> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("MemoryItems")
    }
}

fn failed(error: impl Into<Cause>) -> PortError {
    PortError::Failed(error.into())
}

fn profile<K: ItemKind>(
    key: ItemKey<K>,
    stream: LoadedStream<Item<K>>,
) -> Result<Option<ItemProfile<K>>, PortError> {
    let version = stream.version();
    let events = stream.into_events();
    let item = Item::fold(&events).map_err(failed)?;
    Ok(item.map(|item| ItemProfile::new(key, item, version)))
}

const fn renamed(event: &ItemEvent) -> Option<&Name> {
    match event {
        ItemEvent::Created(label) => Some(label.name()),
        ItemEvent::Renamed(name) => Some(name),
        ItemEvent::Archived
        | ItemEvent::Unarchived
        | ItemEvent::IconChanged(_)
        | ItemEvent::ColorChanged(_) => None,
    }
}

fn shown<K: ItemKind>(query: &PageQuery<K::ItemId>, item: &ItemProfile<K>) -> bool {
    let after = query.cursor();
    query.filter().admits(item.state())
        && after.is_none_or(|last| item.key().item_id() < last)
        && named_like(query.search(), item.name())
}

fn named_like(search: Option<&SearchKey>, name: &Name) -> bool {
    search.is_none_or(|search| name.key().as_str().contains(search.as_str()))
}

fn refused<K: ItemKind>(change: &ItemChange<K>, error: AppendError) -> WriteError {
    let new = change.expected() == ExpectedVersion::NoStream;
    match error {
        AppendError::VersionConflict { .. } | AppendError::NotFound if new => WriteError::IdTaken,
        AppendError::VersionConflict { .. } => WriteError::Stale,
        other => failed(other).into(),
    }
}

impl<K: ItemKind> MemoryItems<K> {
    fn created(&self) -> MutexGuard<'_, Vec<ItemKey<K>>> {
        self.created.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn archived(&self) -> MutexGuard<'_, Archivals<K>> {
        self.archived.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps the time of the archiving, which the folded events do not carry.
    fn stamp(&self, change: &ItemChange<K>) {
        let item_id = change.key().item_id();
        let mut archived = self.archived();
        let before = archived.remove(&item_id);
        let happened = change.context().occurred_at();
        let since = change.event().archival(before, happened);
        archived.extend(since.map(|since| (item_id, since)));
    }

    async fn folded(&self, key: ItemKey<K>) -> Result<Option<ItemProfile<K>>, PortError> {
        let stream = StreamRef::new(key.owner(), key.item_id());
        let found = match self.events.load(stream).await {
            Err(LoadError::NotFound) => Ok(None),
            other => other
                .map_err(failed)
                .and_then(|stream| profile(key, stream)),
        }?;
        let since = self.archived().get(&key.item_id()).copied();
        Ok(found.map(|found| found.since(since)))
    }

    async fn every(&self, owner: UserId) -> Result<Vec<ItemProfile<K>>, PortError> {
        let mut keys = self.created().clone();
        keys.retain(|key| key.owner() == owner);
        folded_each(self, keys).await
    }

    async fn name_is_free(&self, change: &ItemChange<K>) -> Result<(), WriteError> {
        let asked = renamed(change.event()).map(Name::key);
        let holder = match asked {
            Some(name) => self.named(change.key().owner(), &name).await?,
            None => None,
        };
        let other = holder.filter(|item| item.key() != change.key());
        other.map_or(Ok(()), |_| Err(WriteError::NameTaken))
    }

    async fn append(&self, change: &ItemChange<K>) -> Result<(), WriteError> {
        let key = change.key();
        let events = NonEmpty::new(change.event().clone());
        let write = StreamWrite::new(change.expected(), events, change.context());
        let stream = StreamRef::new(key.owner(), key.item_id());
        let appended = self.events.append(stream, write).await;
        appended.map(drop).map_err(|error| refused(change, error))
    }
}

async fn folded_each<K: ItemKind>(
    items: &MemoryItems<K>,
    keys: Vec<ItemKey<K>>,
) -> Result<Vec<ItemProfile<K>>, PortError> {
    let mut found = Vec::new();
    for key in keys {
        found.extend(items.folded(key).await?);
    }
    Ok(found)
}

impl<K: ItemKind> ItemRepository for MemoryItems<K> {
    type Kind = K;

    async fn by_id(&self, item_id: K::ItemId) -> Result<Option<ItemProfile<K>>, PortError> {
        let key = self
            .created()
            .iter()
            .find(|key| key.item_id() == item_id)
            .copied();
        match key {
            Some(key) => self.folded(key).await,
            None => Ok(None),
        }
    }

    async fn named(
        &self,
        owner: UserId,
        name: &NameKey,
    ) -> Result<Option<ItemProfile<K>>, PortError> {
        let items = self.every(owner).await?;
        Ok(items.into_iter().find(|item| item.name().key() == *name))
    }

    async fn list(
        &self,
        owner: UserId,
        query: PageQuery<K::ItemId>,
    ) -> Result<Vec<ItemProfile<K>>, PortError> {
        let mut items = self.every(owner).await?;
        items.retain(|item| shown(&query, item));
        items.sort_by_key(|item| Reverse(item.key().item_id()));
        items.truncate(usize::try_from(query.reach()).unwrap_or(usize::MAX));
        Ok(items)
    }

    async fn write(&self, change: ItemChange<K>) -> Result<(), WriteError> {
        let writing = self.writer.lock().await;
        self.name_is_free(&change).await?;
        self.append(&change).await?;
        self.stamp(&change);
        let new = change.expected() == ExpectedVersion::NoStream;
        new.then(|| self.created().push(change.key()));
        drop(writing);
        Ok(())
    }
}
