//! Create, rename, archive, unarchive, get and list, for any kind of item.

use std::fmt;
use std::sync::Arc;

use muninn_core::calendar::Clock;
use muninn_core::event_store::{EventContext, ExpectedVersion, StreamVersion};
use muninn_core::icon::Icon;
use muninn_core::ids::{CorrelationId, UserId};
use muninn_core::ownership::owned_by;

use super::{ItemChange, ItemRefusal, ItemRepository, Page, PageQuery, PortError, WriteError};
use crate::domain::{Item, ItemEvent, ItemKey, ItemKind, ItemProfile, Label, Name, TagKind};

/// The acting person, the item they name and the request that asks.
#[derive(Debug, Clone, Copy)]
pub struct ItemRequest<K: ItemKind> {
    key: ItemKey<K>,
    correlation: CorrelationId,
}

impl<K: ItemKind> ItemRequest<K> {
    /// The request `correlation` about `key`, whose owner is the acting user.
    #[must_use]
    pub const fn new(key: ItemKey<K>, correlation: CorrelationId) -> Self {
        Self { key, correlation }
    }
}

/// A change to an item the person saw at a version.
#[derive(Debug, Clone, Copy)]
pub struct ItemEdit<K: ItemKind> {
    request: ItemRequest<K>,
    seen: StreamVersion,
}

impl<K: ItemKind> ItemEdit<K> {
    /// A change to what was seen at `seen`.
    #[must_use]
    pub const fn new(request: ItemRequest<K>, seen: StreamVersion) -> Self {
        Self { request, seen }
    }
}

/// An item still at the version the person saw, and the request changing it.
struct Current<K: ItemKind> {
    profile: ItemProfile<K>,
    request: ItemRequest<K>,
}

/// The use cases of one kind of item.
pub struct ItemBook<R> {
    items: R,
    clock: Arc<dyn Clock>,
}

impl<R> fmt::Debug for ItemBook<R> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("ItemBook").finish_non_exhaustive()
    }
}

/// A tag request.
pub type Request = ItemRequest<TagKind>;
/// A change to a tag.
pub type Edit = ItemEdit<TagKind>;
/// The tag use cases.
pub type TagBook<R> = ItemBook<R>;

impl<R: ItemRepository> ItemBook<R> {
    /// The use cases over `items`.
    #[must_use]
    pub fn new(items: R, clock: Arc<dyn Clock>) -> Self {
        Self { items, clock }
    }

    /// The person's item.
    ///
    /// # Errors
    ///
    /// [`ItemRefusal::Unknown`] when they have none with this id.
    pub async fn get(&self, key: ItemKey<R::Kind>) -> Result<ItemProfile<R::Kind>, ItemRefusal> {
        let found = self.items.by_id(key.item_id()).await?;
        owned_by(found, key.owner()).ok_or(ItemRefusal::Unknown)
    }

    /// One page of the person's items.
    ///
    /// # Errors
    ///
    /// When the store fails.
    pub async fn list(
        &self,
        owner: UserId,
        query: PageQuery<<R::Kind as ItemKind>::ItemId>,
    ) -> Result<Page<R::Kind>, ItemRefusal> {
        let found = self.items.list(owner, query.clone()).await?;
        Ok(Page::from_found(&query, found))
    }

    /// The person's item whose name folds to `name`, archived or not.
    pub(super) async fn holder(
        &self,
        owner: UserId,
        name: &Name,
    ) -> Result<Option<ItemProfile<R::Kind>>, ItemRefusal> {
        Ok(self.items.named(owner, &name.key()).await?)
    }

    /// The time the slice reads.
    pub(super) fn now(&self) -> muninn_core::calendar::Instant {
        self.clock.now()
    }

    /// A new item.
    ///
    /// # Errors
    ///
    /// When the id or the name is taken.
    pub async fn create(
        &self,
        request: ItemRequest<R::Kind>,
        label: impl Into<Label> + Send,
    ) -> Result<ItemProfile<R::Kind>, ItemRefusal> {
        let label = label.into();
        let taken = self.items.by_id(request.key.item_id()).await?;
        taken.is_none().then_some(()).ok_or(WriteError::IdTaken)?;
        self.ensure_free(request.key, label.name()).await?;
        let event = ItemEvent::Created(label.clone());
        self.items.write(self.change(request, event)).await?;
        let version = StreamVersion::FIRST;
        Ok(ItemProfile::new(request.key, Item::new(label), version))
    }

    /// Another name. The same name again changes nothing and records nothing.
    ///
    /// # Errors
    ///
    /// When there is no such item, it changed meanwhile or the name is taken.
    pub async fn rename(
        &self,
        edit: ItemEdit<R::Kind>,
        name: Name,
    ) -> Result<ItemProfile<R::Kind>, ItemRefusal> {
        let current = self.current(edit).await?;
        let changed = (*current.profile.name() != name).then_some(name);
        match changed {
            Some(name) => self.renamed(current, name).await,
            None => Ok(current.profile),
        }
    }

    async fn renamed(
        &self,
        current: Current<R::Kind>,
        name: Name,
    ) -> Result<ItemProfile<R::Kind>, ItemRefusal> {
        self.ensure_free(current.profile.key(), &name).await?;
        self.record(current, ItemEvent::Renamed(name)).await
    }

    /// Another icon, or none. The same one again changes nothing and records nothing.
    ///
    /// # Errors
    ///
    /// When there is no such item or it changed meanwhile.
    pub async fn change_icon(
        &self,
        edit: ItemEdit<R::Kind>,
        icon: Option<Icon>,
    ) -> Result<ItemProfile<R::Kind>, ItemRefusal> {
        let current = self.current(edit).await?;
        let changed = (current.profile.icon() != icon).then_some(icon);
        match changed {
            Some(icon) => self.record(current, ItemEvent::IconChanged(icon)).await,
            None => Ok(current.profile),
        }
    }

    /// Stops offering the item.
    ///
    /// # Errors
    ///
    /// When there is no such item, it changed meanwhile or is archived already.
    pub async fn archive(
        &self,
        edit: ItemEdit<R::Kind>,
    ) -> Result<ItemProfile<R::Kind>, ItemRefusal> {
        let current = self.current(edit).await?;
        let event = current.profile.state().archive()?;
        self.record(current, event).await
    }

    /// Offers the item again.
    ///
    /// # Errors
    ///
    /// When there is no such item, it changed meanwhile or is not archived.
    pub async fn unarchive(
        &self,
        edit: ItemEdit<R::Kind>,
    ) -> Result<ItemProfile<R::Kind>, ItemRefusal> {
        let current = self.current(edit).await?;
        let event = current.profile.state().unarchive()?;
        self.record(current, event).await
    }

    /// The item, if it is still at the version the person saw.
    async fn current(&self, edit: ItemEdit<R::Kind>) -> Result<Current<R::Kind>, ItemRefusal> {
        let profile = self.get(edit.request.key).await?;
        let unchanged = profile.version() == edit.seen;
        unchanged.then_some(()).ok_or(WriteError::Stale)?;
        Ok(Current {
            profile,
            request: edit.request,
        })
    }

    async fn ensure_free(&self, key: ItemKey<R::Kind>, name: &Name) -> Result<(), ItemRefusal> {
        let holder = self.items.named(key.owner(), &name.key()).await?;
        let other = holder.filter(|item| item.key() != key);
        other.is_none().then_some(()).ok_or(WriteError::NameTaken)?;
        Ok(())
    }

    fn change(&self, request: ItemRequest<R::Kind>, event: ItemEvent) -> ItemChange<R::Kind> {
        let actor = request.key.owner();
        let context = EventContext::new(actor, self.clock.now(), request.correlation);
        ItemChange::new(request.key, event, context)
    }

    async fn record(
        &self,
        current: Current<R::Kind>,
        event: ItemEvent,
    ) -> Result<ItemProfile<R::Kind>, ItemRefusal> {
        let Current { profile, request } = current;
        let item = profile.item().clone().after(&event)?;
        let change = self.change(request, event);
        let expected = ExpectedVersion::Exact(profile.version());
        self.items.write(change.expecting(expected)).await?;
        let version = profile.version().advanced_by(1);
        let version = version.ok_or_else(|| PortError::Failed("the stream is full".into()))?;
        Ok(ItemProfile::new(profile.key(), item, version))
    }
}
