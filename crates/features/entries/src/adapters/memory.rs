//! The in-memory fake of [`Tags`]: queries fold the in-memory events.

use std::cmp::Reverse;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use muninn_core::event_store::{
    Aggregate as _, AppendError, Cause, EventStream as _, ExpectedVersion, LoadError, LoadedStream,
    NonEmpty, StreamRef, StreamWrite,
};
use muninn_core::ids::UserId;
use muninn_shared::store::events::MemoryEventStream;

use crate::application::{PageQuery, PortError, TagChange, Tags, WriteError};
use crate::domain::{Name, NameKey, Tag, TagEvent, TagId, TagKey, TagProfile};

/// Tags in memory. Clones share them.
#[derive(Clone, Default)]
pub struct MemoryTags {
    events: MemoryEventStream<Tag>,
    created: Arc<Mutex<Vec<TagKey>>>,
    writer: Arc<tokio::sync::Mutex<()>>,
}

impl fmt::Debug for MemoryTags {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("MemoryTags")
    }
}

fn failed(error: impl Into<Cause>) -> PortError {
    PortError::Failed(error.into())
}

fn profile(key: TagKey, stream: LoadedStream<Tag>) -> Result<Option<TagProfile>, PortError> {
    let version = stream.version();
    let events = stream.into_events();
    let tag = Tag::fold(&events).map_err(failed)?;
    Ok(tag.map(|tag| TagProfile::new(key, tag, version)))
}

const fn renamed(event: &TagEvent) -> Option<&Name> {
    match event {
        TagEvent::Created(name) | TagEvent::Renamed(name) => Some(name),
        TagEvent::Archived | TagEvent::Unarchived => None,
    }
}

fn shown(query: PageQuery, tag: &TagProfile) -> bool {
    let after = query.cursor();
    query.filter().admits(tag.state()) && after.is_none_or(|last| tag.key().tag_id() < last)
}

fn refused(change: &TagChange, error: AppendError) -> WriteError {
    let new = change.expected() == ExpectedVersion::NoStream;
    match error {
        AppendError::VersionConflict { .. } | AppendError::NotFound if new => WriteError::IdTaken,
        AppendError::VersionConflict { .. } => WriteError::Stale,
        other => failed(other).into(),
    }
}

impl MemoryTags {
    fn created(&self) -> MutexGuard<'_, Vec<TagKey>> {
        self.created.lock().unwrap_or_else(PoisonError::into_inner)
    }

    async fn folded(&self, key: TagKey) -> Result<Option<TagProfile>, PortError> {
        let stream = StreamRef::new(key.owner(), key.tag_id());
        match self.events.load(stream).await {
            Err(LoadError::NotFound) => Ok(None),
            other => other
                .map_err(failed)
                .and_then(|stream| profile(key, stream)),
        }
    }

    async fn every(&self, owner: UserId) -> Result<Vec<TagProfile>, PortError> {
        let mut keys = self.created().clone();
        keys.retain(|key| key.owner() == owner);
        folded_each(self, keys).await
    }

    async fn name_is_free(&self, change: &TagChange) -> Result<(), WriteError> {
        let asked = renamed(change.event()).map(Name::key);
        let holder = match asked {
            Some(name) => self.named(change.key().owner(), &name).await?,
            None => None,
        };
        let other = holder.filter(|tag| tag.key() != change.key());
        other.map_or(Ok(()), |_| Err(WriteError::NameTaken))
    }

    async fn append(&self, change: &TagChange) -> Result<(), WriteError> {
        let key = change.key();
        let events = NonEmpty::new(change.event().clone());
        let write = StreamWrite::new(change.expected(), events, change.context());
        let stream = StreamRef::new(key.owner(), key.tag_id());
        let appended = self.events.append(stream, write).await;
        appended.map(drop).map_err(|error| refused(change, error))
    }
}

async fn folded_each(tags: &MemoryTags, keys: Vec<TagKey>) -> Result<Vec<TagProfile>, PortError> {
    let mut found = Vec::new();
    for key in keys {
        found.extend(tags.folded(key).await?);
    }
    Ok(found)
}

impl Tags for MemoryTags {
    async fn by_id(&self, tag_id: TagId) -> Result<Option<TagProfile>, PortError> {
        let key = self
            .created()
            .iter()
            .find(|key| key.tag_id() == tag_id)
            .copied();
        match key {
            Some(key) => self.folded(key).await,
            None => Ok(None),
        }
    }

    async fn named(&self, owner: UserId, name: &NameKey) -> Result<Option<TagProfile>, PortError> {
        let tags = self.every(owner).await?;
        Ok(tags.into_iter().find(|tag| tag.name().key() == *name))
    }

    async fn list(&self, owner: UserId, query: PageQuery) -> Result<Vec<TagProfile>, PortError> {
        let mut tags = self.every(owner).await?;
        tags.retain(|tag| shown(query, tag));
        tags.sort_by_key(|tag| Reverse(tag.key().tag_id()));
        tags.truncate(usize::try_from(query.reach()).unwrap_or(usize::MAX));
        Ok(tags)
    }

    async fn write(&self, change: TagChange) -> Result<(), WriteError> {
        let writing = self.writer.lock().await;
        self.name_is_free(&change).await?;
        self.append(&change).await?;
        let new = change.expected() == ExpectedVersion::NoStream;
        new.then(|| self.created().push(change.key()));
        drop(writing);
        Ok(())
    }
}
