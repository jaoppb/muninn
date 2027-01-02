//! What the use cases need from a store.

use std::future::Future;

use muninn_core::event_store::{EventContext, ExpectedVersion};
use muninn_core::ids::UserId;

use super::{PortError, WriteError};
use crate::domain::{Choice, ChoiceChange, DefaultChange, PreferenceEvent};

/// One event to append to a person's choice.
#[derive(Debug, Clone)]
pub struct ChoiceWrite {
    owner: UserId,
    expected: ExpectedVersion,
    event: PreferenceEvent,
    context: EventContext,
}

impl ChoiceWrite {
    /// `event` on the choice of the person who acts in `context`.
    #[must_use]
    pub const fn new(
        context: EventContext,
        expected: ExpectedVersion,
        event: PreferenceEvent,
    ) -> Self {
        Self {
            owner: context.actor(),
            expected,
            event,
            context,
        }
    }

    /// Whose choice.
    #[must_use]
    pub const fn owner(&self) -> UserId {
        self.owner
    }

    /// The version the choice has to be at.
    #[must_use]
    pub const fn expected(&self) -> ExpectedVersion {
        self.expected
    }

    /// The event.
    #[must_use]
    pub const fn event(&self) -> &PreferenceEvent {
        &self.event
    }

    /// Who, when and why.
    #[must_use]
    pub const fn context(&self) -> EventContext {
        self.context
    }
}

/// The choices of every person and the history of the server's default.
pub trait Preferences: Send + Sync {
    /// What `owner` chose.
    fn choice(&self, owner: UserId) -> impl Future<Output = Result<Choice, PortError>> + Send;

    /// Every choice `owner` made, oldest first.
    fn choices(
        &self,
        owner: UserId,
    ) -> impl Future<Output = Result<Vec<ChoiceChange>, PortError>> + Send;

    /// Every default the server had, oldest first.
    fn defaults(&self) -> impl Future<Output = Result<Vec<DefaultChange>, PortError>> + Send;

    /// Appends the change, refused when the choice is no longer at the expected version.
    fn write(&self, change: ChoiceWrite) -> impl Future<Output = Result<(), WriteError>> + Send;

    /// Adds a default to the history.
    fn record_default(
        &self,
        change: DefaultChange,
    ) -> impl Future<Output = Result<(), PortError>> + Send;
}
