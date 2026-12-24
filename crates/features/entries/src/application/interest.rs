//! The tag carried interest counts in: an own tag of that name, or one made for the person.

use std::future::Future;
use std::sync::Arc;

use muninn_core::event_store::EventContext;
use muninn_core::ids::{CorrelationId, IdGenerator, UserId};

use super::{ItemBook, ItemRefusal, ItemRepository, PortError, Request, WriteError};
use crate::domain::{InterestEvent, Name, TagId, TagKey, TagKind};

/// The first and only event of a person's choice.
#[derive(Debug, Clone, Copy)]
pub struct InterestChange {
    owner: UserId,
    event: InterestEvent,
    context: EventContext,
}

impl InterestChange {
    /// The choice of `owner`.
    #[must_use]
    pub const fn new(owner: UserId, event: InterestEvent, context: EventContext) -> Self {
        Self {
            owner,
            event,
            context,
        }
    }

    /// Whose.
    #[must_use]
    pub const fn owner(&self) -> UserId {
        self.owner
    }

    /// What was chosen.
    #[must_use]
    pub const fn event(&self) -> InterestEvent {
        self.event
    }

    /// Who does it, when and why.
    #[must_use]
    pub const fn context(&self) -> EventContext {
        self.context
    }
}

/// The choices of every person.
pub trait InterestChoices: Send + Sync + 'static {
    /// The tag `owner` has for interest.
    fn chosen(
        &self,
        owner: UserId,
    ) -> impl Future<Output = Result<Option<TagId>, PortError>> + Send;

    /// Records the choice, unless there is one already.
    fn choose(&self, change: InterestChange)
    -> impl Future<Output = Result<(), WriteError>> + Send;
}

/// Why no tag was chosen.
#[derive(Debug, thiserror::Error)]
pub enum InterestRefusal {
    /// The tag could not be made.
    #[error(transparent)]
    Tag(#[from] ItemRefusal),
    /// The choice was not stored.
    #[error(transparent)]
    Write(#[from] WriteError),
    /// The store.
    #[error(transparent)]
    Port(#[from] PortError),
}

/// Who asks, and what the tag is called for them.
#[derive(Debug, Clone)]
pub struct InterestAsking {
    owner: UserId,
    name: Name,
    correlation: CorrelationId,
}

impl InterestAsking {
    /// `owner`, whose tag is `name` in their language.
    #[must_use]
    pub const fn new(owner: UserId, name: Name, correlation: CorrelationId) -> Self {
        Self {
            owner,
            name,
            correlation,
        }
    }
}

/// Makes sure a person has a tag for carried interest.
pub struct InterestBook<C, T> {
    choices: C,
    tags: Arc<ItemBook<T>>,
    ids: Arc<dyn IdGenerator + Send + Sync>,
}

impl<C, T> std::fmt::Debug for InterestBook<C, T> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("InterestBook")
            .finish_non_exhaustive()
    }
}

impl<C: InterestChoices, T: ItemRepository<Kind = TagKind>> InterestBook<C, T> {
    /// Choosing among `tags`.
    #[must_use]
    pub fn new(
        choices: C,
        tags: Arc<ItemBook<T>>,
        ids: Arc<dyn IdGenerator + Send + Sync>,
    ) -> Self {
        Self { choices, tags, ids }
    }

    /// The person's interest tag, choosing one the first time: their tag of that name, or a new
    /// one. Once chosen it stays, whatever happens to the tag.
    ///
    /// # Errors
    ///
    /// [`InterestRefusal`] when the store fails.
    pub async fn ensure(&self, asking: InterestAsking) -> Result<TagId, InterestRefusal> {
        match self.choices.chosen(asking.owner).await? {
            Some(chosen) => Ok(chosen),
            None => self.first(&asking).await,
        }
    }

    async fn first(&self, asking: &InterestAsking) -> Result<TagId, InterestRefusal> {
        let tag = self.named(asking).await?;
        self.choose(asking, tag).await
    }

    async fn named(&self, asking: &InterestAsking) -> Result<TagId, InterestRefusal> {
        let held = self.tags.holder(asking.owner, &asking.name).await?;
        match held {
            Some(found) => Ok(found.key().item_id()),
            None => self.made(asking).await,
        }
    }

    async fn made(&self, asking: &InterestAsking) -> Result<TagId, InterestRefusal> {
        let tag_id: TagId = TagId::from(self.ids.next_uuid());
        let key = TagKey::new(asking.owner, tag_id);
        let request = Request::new(key, asking.correlation);
        match self.tags.create(request, asking.name.clone()).await {
            Ok(_) => Ok(tag_id),
            Err(ItemRefusal::Write(WriteError::NameTaken)) => self.raced(asking).await,
            Err(refusal) => Err(refusal.into()),
        }
    }

    /// Another request took the name since it was looked for.
    async fn raced(&self, asking: &InterestAsking) -> Result<TagId, InterestRefusal> {
        let held = self.tags.holder(asking.owner, &asking.name).await?;
        let found = held.ok_or(ItemRefusal::Unknown)?;
        Ok(found.key().item_id())
    }

    async fn choose(&self, asking: &InterestAsking, tag: TagId) -> Result<TagId, InterestRefusal> {
        let context = EventContext::new(asking.owner, self.tags.now(), asking.correlation);
        let event = InterestEvent::TagChosen(tag);
        let change = InterestChange::new(asking.owner, event, context);
        match self.choices.choose(change).await {
            Ok(()) => Ok(tag),
            Err(WriteError::IdTaken) => self.theirs(asking, tag).await,
            Err(error) => Err(error.into()),
        }
    }

    /// Another request chose first.
    async fn theirs(&self, asking: &InterestAsking, tag: TagId) -> Result<TagId, InterestRefusal> {
        let first = self.choices.chosen(asking.owner).await?;
        Ok(first.unwrap_or(tag))
    }
}
