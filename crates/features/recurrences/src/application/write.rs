//! What a use case appends to a recurrence.

use muninn_core::event_store::{EventContext, ExpectedVersion, NonEmpty};

use crate::domain::{RecurrenceEvent, RecurrenceKey};

/// The events to append to a recurrence, in order.
#[derive(Debug, Clone)]
pub struct RecurrenceWrite {
    key: RecurrenceKey,
    expected: ExpectedVersion,
    events: NonEmpty<RecurrenceEvent>,
    context: EventContext,
}

impl RecurrenceWrite {
    /// `events` as the first of the recurrence `key`.
    #[must_use]
    pub const fn new(
        key: RecurrenceKey,
        events: NonEmpty<RecurrenceEvent>,
        context: EventContext,
    ) -> Self {
        Self {
            key,
            expected: ExpectedVersion::NoStream,
            events,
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

    /// The events.
    #[must_use]
    pub const fn events(&self) -> &NonEmpty<RecurrenceEvent> {
        &self.events
    }

    /// Who, when and why.
    #[must_use]
    pub const fn context(&self) -> EventContext {
        self.context
    }
}
