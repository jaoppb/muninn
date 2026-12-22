//! What the use cases need from the outside.

use std::future::Future;

use muninn_core::event_store::{EventContext, ExpectedVersion};
use muninn_core::ids::UserId;

use super::{PageQuery, PortError, WriteError};
use crate::domain::{ItemEvent, ItemKey, ItemKind, ItemProfile, NameKey, TagKind};

/// One event to add to one item.
#[derive(Debug, Clone)]
pub struct ItemChange<K: ItemKind> {
    key: ItemKey<K>,
    expected: ExpectedVersion,
    event: ItemEvent,
    context: EventContext,
}

impl<K: ItemKind> ItemChange<K> {
    /// The first event of the item `key`, which must have no stream yet.
    #[must_use]
    pub const fn new(key: ItemKey<K>, event: ItemEvent, context: EventContext) -> Self {
        Self {
            key,
            expected: ExpectedVersion::NoStream,
            event,
            context,
        }
    }

    /// The same change to an item whose stream is at `expected`.
    #[must_use]
    pub const fn expecting(mut self, expected: ExpectedVersion) -> Self {
        self.expected = expected;
        self
    }

    /// Which item.
    #[must_use]
    pub const fn key(&self) -> ItemKey<K> {
        self.key
    }

    /// Where its stream must be.
    #[must_use]
    pub const fn expected(&self) -> ExpectedVersion {
        self.expected
    }

    /// What happens to it.
    #[must_use]
    pub const fn event(&self) -> &ItemEvent {
        &self.event
    }

    /// Who does it, when and why.
    #[must_use]
    pub const fn context(&self) -> EventContext {
        self.context
    }
}

/// The items of one kind, of every person.
pub trait ItemRepository: Send + Sync + 'static {
    /// The kind it holds.
    type Kind: ItemKind;

    /// The item with this id, whoever owns it.
    fn by_id(
        &self,
        item_id: <Self::Kind as ItemKind>::ItemId,
    ) -> impl Future<Output = Result<Option<ItemProfile<Self::Kind>>, PortError>> + Send;

    /// The item of `owner` whose name folds to `name`, archived or not.
    fn named(
        &self,
        owner: UserId,
        name: &NameKey,
    ) -> impl Future<Output = Result<Option<ItemProfile<Self::Kind>>, PortError>> + Send;

    /// Up to [`PageQuery::reach`] items of `owner` that the query shows, newest id first.
    fn list(
        &self,
        owner: UserId,
        query: PageQuery<<Self::Kind as ItemKind>::ItemId>,
    ) -> impl Future<Output = Result<Vec<ItemProfile<Self::Kind>>, PortError>> + Send;

    /// Appends the event, unless the id or the name is taken or the stream moved.
    fn write(
        &self,
        change: ItemChange<Self::Kind>,
    ) -> impl Future<Output = Result<(), WriteError>> + Send;
}

/// The tags of every person.
pub trait Tags: ItemRepository<Kind = TagKind> {}

impl<R: ItemRepository<Kind = TagKind>> Tags for R {}
