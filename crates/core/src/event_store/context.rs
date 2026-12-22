//! Who caused an append, when and why.

use crate::calendar::Instant;
use crate::ids::{CorrelationId, EventId, UserId};

/// The metadata stored with every event of one append.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventContext {
    actor: UserId,
    occurred_at: Instant,
    correlation: CorrelationId,
    causation: Option<EventId>,
}

impl EventContext {
    /// The context of events caused directly by a command.
    #[must_use]
    pub const fn new(actor: UserId, occurred_at: Instant, correlation: CorrelationId) -> Self {
        Self {
            actor,
            occurred_at,
            correlation,
            causation: None,
        }
    }

    /// The same context for events caused by an earlier event.
    #[must_use]
    pub const fn caused_by(mut self, cause: EventId) -> Self {
        self.causation = Some(cause);
        self
    }

    /// The user who issued the command.
    #[must_use]
    pub const fn actor(&self) -> UserId {
        self.actor
    }

    /// When the use case decided.
    #[must_use]
    pub const fn occurred_at(&self) -> Instant {
        self.occurred_at
    }

    /// The request or job that led to the events.
    #[must_use]
    pub const fn correlation(&self) -> CorrelationId {
        self.correlation
    }

    /// The event that caused these, if a command did not.
    #[must_use]
    pub const fn causation(&self) -> Option<EventId> {
        self.causation
    }
}
