//! Create, rename, archive, unarchive, get and list.

use std::fmt;
use std::sync::Arc;

use muninn_core::calendar::Clock;
use muninn_core::event_store::{EventContext, ExpectedVersion, StreamVersion};
use muninn_core::ids::{CorrelationId, UserId};
use muninn_core::ownership::owned_by;

use super::{Page, PageQuery, PortError, TagChange, TagRefusal, Tags, WriteError};
use crate::domain::{Name, Tag, TagEvent, TagKey, TagProfile};

/// The acting person, the tag they name and the request that asks.
#[derive(Debug, Clone, Copy)]
pub struct Request {
    key: TagKey,
    correlation: CorrelationId,
}

impl Request {
    /// The request `correlation` about `key`, whose owner is the acting user.
    #[must_use]
    pub const fn new(key: TagKey, correlation: CorrelationId) -> Self {
        Self { key, correlation }
    }
}

/// A change to a tag the person saw at a version.
#[derive(Debug, Clone, Copy)]
pub struct Edit {
    request: Request,
    seen: StreamVersion,
}

impl Edit {
    /// A change to what was seen at `seen`.
    #[must_use]
    pub const fn new(request: Request, seen: StreamVersion) -> Self {
        Self { request, seen }
    }
}

/// A tag still at the version the person saw, and the request changing it.
struct Current {
    profile: TagProfile,
    request: Request,
}

/// The tag use cases.
pub struct TagBook<R> {
    tags: R,
    clock: Arc<dyn Clock>,
}

impl<R> fmt::Debug for TagBook<R> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("TagBook").finish_non_exhaustive()
    }
}

impl<R: Tags> TagBook<R> {
    /// The use cases over `tags`.
    #[must_use]
    pub fn new(tags: R, clock: Arc<dyn Clock>) -> Self {
        Self { tags, clock }
    }

    /// The person's tag.
    ///
    /// # Errors
    ///
    /// [`TagRefusal::Unknown`] when they have none with this id.
    pub async fn get(&self, key: TagKey) -> Result<TagProfile, TagRefusal> {
        let found = self.tags.by_id(key.tag_id()).await?;
        owned_by(found, key.owner()).ok_or(TagRefusal::Unknown)
    }

    /// One page of the person's tags.
    ///
    /// # Errors
    ///
    /// When the store fails.
    pub async fn list(&self, owner: UserId, query: PageQuery) -> Result<Page, TagRefusal> {
        let found = self.tags.list(owner, query).await?;
        Ok(Page::from_found(query, found))
    }

    /// A new tag.
    ///
    /// # Errors
    ///
    /// When the id or the name is taken.
    pub async fn create(&self, request: Request, name: Name) -> Result<TagProfile, TagRefusal> {
        let taken = self.tags.by_id(request.key.tag_id()).await?;
        taken.is_none().then_some(()).ok_or(WriteError::IdTaken)?;
        self.ensure_free(request.key, &name).await?;
        let event = TagEvent::Created(name.clone());
        self.tags.write(self.change(request, event)).await?;
        let version = StreamVersion::FIRST;
        Ok(TagProfile::new(request.key, Tag::new(name), version))
    }

    /// Another name. The same name again changes nothing and records nothing.
    ///
    /// # Errors
    ///
    /// When there is no such tag, it changed meanwhile or the name is taken.
    pub async fn rename(&self, edit: Edit, name: Name) -> Result<TagProfile, TagRefusal> {
        let current = self.current(edit).await?;
        let changed = (*current.profile.name() != name).then_some(name);
        match changed {
            Some(name) => self.renamed(current, name).await,
            None => Ok(current.profile),
        }
    }

    async fn renamed(&self, current: Current, name: Name) -> Result<TagProfile, TagRefusal> {
        self.ensure_free(current.profile.key(), &name).await?;
        self.record(current, TagEvent::Renamed(name)).await
    }

    /// Stops offering the tag.
    ///
    /// # Errors
    ///
    /// When there is no such tag, it changed meanwhile or is archived already.
    pub async fn archive(&self, edit: Edit) -> Result<TagProfile, TagRefusal> {
        let current = self.current(edit).await?;
        let event = current.profile.state().archive()?;
        self.record(current, event).await
    }

    /// Offers the tag again.
    ///
    /// # Errors
    ///
    /// When there is no such tag, it changed meanwhile or is not archived.
    pub async fn unarchive(&self, edit: Edit) -> Result<TagProfile, TagRefusal> {
        let current = self.current(edit).await?;
        let event = current.profile.state().unarchive()?;
        self.record(current, event).await
    }

    /// The tag, if it is still at the version the person saw.
    async fn current(&self, edit: Edit) -> Result<Current, TagRefusal> {
        let profile = self.get(edit.request.key).await?;
        let unchanged = profile.version() == edit.seen;
        unchanged.then_some(()).ok_or(WriteError::Stale)?;
        Ok(Current {
            profile,
            request: edit.request,
        })
    }

    async fn ensure_free(&self, key: TagKey, name: &Name) -> Result<(), TagRefusal> {
        let holder = self.tags.named(key.owner(), &name.key()).await?;
        let other = holder.filter(|tag| tag.key() != key);
        other.is_none().then_some(()).ok_or(WriteError::NameTaken)?;
        Ok(())
    }

    fn change(&self, request: Request, event: TagEvent) -> TagChange {
        let actor = request.key.owner();
        let context = EventContext::new(actor, self.clock.now(), request.correlation);
        TagChange::new(request.key, event, context)
    }

    async fn record(&self, current: Current, event: TagEvent) -> Result<TagProfile, TagRefusal> {
        let Current { profile, request } = current;
        let tag = profile.tag().clone().after(&event)?;
        let change = self.change(request, event);
        let expected = ExpectedVersion::Exact(profile.version());
        self.tags.write(change.expecting(expected)).await?;
        let version = profile.version().advanced_by(1);
        let version = version.ok_or_else(|| PortError::Failed("the stream is full".into()))?;
        Ok(TagProfile::new(profile.key(), tag, version))
    }
}
