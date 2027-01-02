//! Read and change a person's language and theme.

use muninn_core::event_store::{EventContext, ExpectedVersion, StreamVersion};
use muninn_core::ids::{CorrelationId, UserId};

use super::{DisplayWrite, PortError, PreferenceBook, PreferenceRefusal, Preferences, WriteError};
use crate::domain::{Display, DisplayEvent};

/// A person asking to change their language or their theme.
#[derive(Debug, Clone)]
pub struct Picking {
    actor: UserId,
    correlation: CorrelationId,
    seen: Option<StreamVersion>,
    event: DisplayEvent,
}

impl Picking {
    /// `actor` wants what `event` chooses.
    #[must_use]
    pub const fn new(actor: UserId, correlation: CorrelationId, event: DisplayEvent) -> Self {
        Self {
            actor,
            correlation,
            seen: None,
            event,
        }
    }

    /// Having seen that preference at `seen`, `None` for never chosen.
    #[must_use]
    pub const fn having_seen(mut self, seen: Option<StreamVersion>) -> Self {
        self.seen = seen;
        self
    }
}

impl<R: Preferences> PreferenceBook<R> {
    /// The person's language and theme.
    ///
    /// # Errors
    ///
    /// When the store fails.
    pub async fn display(&self, actor: UserId) -> Result<Display, PortError> {
        self.preferences().display(actor).await
    }

    /// Chooses a language or a theme. Choosing what is chosen changes nothing.
    ///
    /// # Errors
    ///
    /// [`WriteError::Stale`] when the preference moved on since the person saw it.
    pub async fn pick(&self, asked: Picking) -> Result<Display, PreferenceRefusal> {
        let current = self.preferences().display(asked.actor).await?;
        let unchanged = (current.version_of(asked.event) == asked.seen).then_some(());
        unchanged.ok_or(WriteError::Stale)?;
        let news = (!current.holds(asked.event)).then_some(&asked);
        self.record(news).await?;
        Ok(self.preferences().display(asked.actor).await?)
    }

    /// Records what is asked, `None` when it is chosen already.
    async fn record(&self, news: Option<&Picking>) -> Result<(), WriteError> {
        match news {
            Some(asked) => self.write_pick(asked).await,
            None => Ok(()),
        }
    }

    async fn write_pick(&self, asked: &Picking) -> Result<(), WriteError> {
        let context = EventContext::new(asked.actor, self.clock().now(), asked.correlation);
        let expected = asked
            .seen
            .map_or(ExpectedVersion::NoStream, ExpectedVersion::Exact);
        let change = DisplayWrite::new(context, expected, asked.event);
        self.preferences().pick(change).await
    }
}
