//! What the use cases need from outside the slice.

use std::future::Future;

use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::{EventContext, ExpectedVersion};
use muninn_core::ids::UserId;
use muninn_core::money::Currency;

use super::{PageQuery, PortError, WriteError};
use crate::domain::{RecurrenceEvent, RecurrenceKey, RecurrenceProfile, Reference};

/// One event to append to a recurrence.
#[derive(Debug, Clone)]
pub struct RecurrenceWrite {
    key: RecurrenceKey,
    expected: ExpectedVersion,
    event: RecurrenceEvent,
    context: EventContext,
}

impl RecurrenceWrite {
    /// `event` as the declaration of the recurrence `key`.
    #[must_use]
    pub const fn new(key: RecurrenceKey, event: RecurrenceEvent, context: EventContext) -> Self {
        Self {
            key,
            expected: ExpectedVersion::NoStream,
            event,
            context,
        }
    }

    /// The same for a recurrence at the version `expected`.
    #[must_use]
    pub const fn expecting(mut self, expected: ExpectedVersion) -> Self {
        self.expected = expected;
        self
    }

    /// Which recurrence.
    #[must_use]
    pub const fn key(&self) -> RecurrenceKey {
        self.key
    }

    /// The version it has to be at.
    #[must_use]
    pub const fn expected(&self) -> ExpectedVersion {
        self.expected
    }

    /// The event.
    #[must_use]
    pub const fn event(&self) -> &RecurrenceEvent {
        &self.event
    }

    /// Who, when and why.
    #[must_use]
    pub const fn context(&self) -> EventContext {
        self.context
    }
}

/// The recurrences of every person.
pub trait Recurrences: Send + Sync {
    /// The recurrence of `key`, `None` when its owner has none with this id.
    fn load(
        &self,
        key: RecurrenceKey,
    ) -> impl Future<Output = Result<Option<RecurrenceProfile>, PortError>> + Send;

    /// `owner`'s recurrences after the cursor of `query`, newest first, at most its reach.
    fn page(
        &self,
        owner: UserId,
        query: PageQuery,
    ) -> impl Future<Output = Result<Vec<RecurrenceProfile>, PortError>> + Send;

    /// Appends the event, refused when the recurrence is no longer at the expected version.
    fn write(&self, change: RecurrenceWrite)
    -> impl Future<Output = Result<(), WriteError>> + Send;
}

/// Whether a record takes new references.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Availability {
    /// It does.
    Active,
    /// It does not.
    Archived,
}

/// What matters about a record another slice keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Standing {
    availability: Availability,
    currency: Option<Currency>,
}

impl Standing {
    /// A record without a currency.
    #[must_use]
    pub const fn new(availability: Availability) -> Self {
        Self {
            availability,
            currency: None,
        }
    }

    /// The same holding money in `currency`.
    #[must_use]
    pub const fn in_currency(mut self, currency: Currency) -> Self {
        self.currency = Some(currency);
        self
    }

    /// Whether it takes new references.
    #[must_use]
    pub const fn availability(self) -> Availability {
        self.availability
    }

    /// The currency of an account or card.
    #[must_use]
    pub const fn currency(self) -> Option<Currency> {
        self.currency
    }
}

/// The accounts, cards, places, sources and tags recurrences refer to.
pub trait Catalog: Send + Sync {
    /// The standing of `owner`'s record, `None` when they have none.
    fn standing(
        &self,
        owner: UserId,
        reference: Reference,
    ) -> impl Future<Output = Result<Option<Standing>, PortError>> + Send;
}

/// Which day it is for a person.
pub trait Today: Send + Sync {
    /// `owner`'s day now.
    fn today(&self, owner: UserId) -> impl Future<Output = Result<CalendarDate, PortError>> + Send;
}

/// What a book of recurrences is built from.
pub trait RecurrenceBookPorts: Send + Sync + 'static {
    /// The store.
    type Store: Recurrences;
    /// The records of other slices.
    type Catalog: Catalog;
    /// The person's day.
    type Today: Today;
}
