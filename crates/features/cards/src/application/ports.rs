//! What the use cases need from the outside.

use std::future::Future;

use muninn_core::event_store::{EventContext, ExpectedVersion};
use muninn_core::ids::UserId;

use super::{PageQuery, PortError, WriteError};
use crate::domain::{CardEvent, CardKey, CardProfile, CreditCardId};

/// One event to add to one card.
#[derive(Debug, Clone)]
pub struct CardChange {
    key: CardKey,
    expected: ExpectedVersion,
    event: CardEvent,
    context: EventContext,
}

impl CardChange {
    /// The first event of the card `key`, which must have no stream yet.
    #[must_use]
    pub const fn new(key: CardKey, event: CardEvent, context: EventContext) -> Self {
        Self {
            key,
            expected: ExpectedVersion::NoStream,
            event,
            context,
        }
    }

    /// The same change to a card whose stream is at `expected`.
    #[must_use]
    pub const fn expecting(mut self, expected: ExpectedVersion) -> Self {
        self.expected = expected;
        self
    }

    /// Which card.
    #[must_use]
    pub const fn key(&self) -> CardKey {
        self.key
    }

    /// Where its stream must be.
    #[must_use]
    pub const fn expected(&self) -> ExpectedVersion {
        self.expected
    }

    /// What happens to it.
    #[must_use]
    pub const fn event(&self) -> &CardEvent {
        &self.event
    }

    /// Who does it, when and why.
    #[must_use]
    pub const fn context(&self) -> EventContext {
        self.context
    }
}

/// The credit cards of every person.
pub trait Cards: Send + Sync + 'static {
    /// The card with this id, whoever owns it.
    fn by_id(
        &self,
        card_id: CreditCardId,
    ) -> impl Future<Output = Result<Option<CardProfile>, PortError>> + Send;

    /// Up to [`PageQuery::reach`] cards of `owner`, archived or not, newest id first.
    fn list(
        &self,
        owner: UserId,
        query: PageQuery,
    ) -> impl Future<Output = Result<Vec<CardProfile>, PortError>> + Send;

    /// Appends the event, unless the id is taken or the stream moved.
    fn write(&self, change: CardChange) -> impl Future<Output = Result<(), WriteError>> + Send;
}
