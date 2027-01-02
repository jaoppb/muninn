//! What the use cases need from the outside.

use std::future::Future;

use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::{EventContext, ExpectedVersion};
use muninn_core::ids::UserId;
use muninn_core::money::{Currency, Money};

use super::{Ledgers, PageQuery, PortError, WriteError};
use crate::domain::{CardEvent, CardKey, CardProfile, CreditCardId, CycleHistory, Purchase};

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

/// The credit cards of every person, and their statements' ledgers.
pub trait Cards: Ledgers {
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

    /// The closing days the card had, oldest first; empty when there is no such card.
    fn cycles(
        &self,
        card_id: CreditCardId,
    ) -> impl Future<Output = Result<CycleHistory, PortError>> + Send;

    /// Appends the event, unless the id is taken or the stream moved.
    fn write(&self, change: CardChange) -> impl Future<Output = Result<(), WriteError>> + Send;
}

/// The day it is for a person.
pub trait Today: Send + Sync + 'static {
    /// Today for `owner`.
    fn today(&self, owner: UserId) -> impl Future<Output = Result<CalendarDate, PortError>> + Send;
}

/// Which purchases a sum is over: those on one card, in its currency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpendingQuery {
    key: CardKey,
    currency: Currency,
}

impl SpendingQuery {
    /// What was spent on `key` in `currency`.
    #[must_use]
    pub const fn new(key: CardKey, currency: Currency) -> Self {
        Self { key, currency }
    }

    /// Which card, of whom.
    #[must_use]
    pub const fn key(&self) -> CardKey {
        self.key
    }

    /// The currency.
    #[must_use]
    pub const fn currency(&self) -> Currency {
        self.currency
    }
}

/// What was spent on the cards, which another slice records.
pub trait Spending: Send + Sync + 'static {
    /// The sum of the purchases that count, on any date.
    fn spent(&self, query: SpendingQuery) -> impl Future<Output = Result<Money, PortError>> + Send;

    /// The purchases that count, on any date, newest first.
    fn purchases(
        &self,
        query: SpendingQuery,
    ) -> impl Future<Output = Result<Vec<Purchase>, PortError>> + Send;
}
