//! What the use cases need from the outside.

use std::future::Future;

use muninn_core::event_store::{EventContext, ExpectedVersion};
use muninn_core::ids::UserId;

use super::{PageQuery, PortError, WriteError};
use crate::domain::{NameKey, TagEvent, TagId, TagKey, TagProfile};

/// One event to add to one tag.
#[derive(Debug, Clone)]
pub struct TagChange {
    key: TagKey,
    expected: ExpectedVersion,
    event: TagEvent,
    context: EventContext,
}

impl TagChange {
    /// The first event of the tag `key`, which must have no stream yet.
    #[must_use]
    pub const fn new(key: TagKey, event: TagEvent, context: EventContext) -> Self {
        Self {
            key,
            expected: ExpectedVersion::NoStream,
            event,
            context,
        }
    }

    /// The same change to a tag whose stream is at `expected`.
    #[must_use]
    pub const fn expecting(mut self, expected: ExpectedVersion) -> Self {
        self.expected = expected;
        self
    }

    /// Which tag.
    #[must_use]
    pub const fn key(&self) -> TagKey {
        self.key
    }

    /// Where its stream must be.
    #[must_use]
    pub const fn expected(&self) -> ExpectedVersion {
        self.expected
    }

    /// What happens to it.
    #[must_use]
    pub const fn event(&self) -> &TagEvent {
        &self.event
    }

    /// Who does it, when and why.
    #[must_use]
    pub const fn context(&self) -> EventContext {
        self.context
    }
}

/// The tags of every person.
pub trait Tags: Send + Sync + 'static {
    /// The tag with this id, whoever owns it.
    fn by_id(
        &self,
        tag_id: TagId,
    ) -> impl Future<Output = Result<Option<TagProfile>, PortError>> + Send;

    /// The tag of `owner` whose name folds to `name`, archived or not.
    fn named(
        &self,
        owner: UserId,
        name: &NameKey,
    ) -> impl Future<Output = Result<Option<TagProfile>, PortError>> + Send;

    /// Up to [`PageQuery::reach`] tags of `owner` that the query shows, newest id first.
    fn list(
        &self,
        owner: UserId,
        query: PageQuery,
    ) -> impl Future<Output = Result<Vec<TagProfile>, PortError>> + Send;

    /// Appends the event, unless the id or the name is taken or the stream moved.
    fn write(&self, change: TagChange) -> impl Future<Output = Result<(), WriteError>> + Send;
}
