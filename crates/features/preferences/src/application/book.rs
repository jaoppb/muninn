//! Read and change a person's time zone, and say which day it is for them.

use std::fmt;
use std::sync::Arc;

use muninn_core::calendar::{CalendarDate, Clock, TimeZone};
use muninn_core::event_store::{EventContext, ExpectedVersion, StreamVersion};
use muninn_core::ids::{CorrelationId, UserId};

use super::{ChoiceWrite, PortError, PreferenceRefusal, Preferences, WriteError};
use crate::domain::{Choice, DefaultChange, PreferenceEvent, ZoneHistory, ZoneSettings};

/// A person asking to change their zone.
#[derive(Debug, Clone)]
pub struct Choosing {
    actor: UserId,
    correlation: CorrelationId,
    seen: Option<StreamVersion>,
    zone: Option<TimeZone>,
}

impl Choosing {
    /// `actor` wants `zone`, or the server's default for `None`.
    #[must_use]
    pub const fn new(actor: UserId, correlation: CorrelationId, zone: Option<TimeZone>) -> Self {
        Self {
            actor,
            correlation,
            seen: None,
            zone,
        }
    }

    /// Having seen the choice at `seen`, `None` for never chosen.
    #[must_use]
    pub const fn having_seen(mut self, seen: Option<StreamVersion>) -> Self {
        self.seen = seen;
        self
    }

    /// The event that takes `current` there, `None` when it is there already.
    fn event(&self, current: &Choice) -> Option<PreferenceEvent> {
        (current.zone() != self.zone.as_ref()).then(|| self.wanted())
    }

    fn wanted(&self) -> PreferenceEvent {
        let zone = self.zone.clone();
        zone.map_or(
            PreferenceEvent::TimeZoneCleared,
            PreferenceEvent::TimeZoneChosen,
        )
    }
}

/// The preference use cases. Each is about the acting person only.
pub struct PreferenceBook<R> {
    preferences: R,
    clock: Arc<dyn Clock>,
}

impl<R> fmt::Debug for PreferenceBook<R> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PreferenceBook")
            .finish_non_exhaustive()
    }
}

impl<R: Preferences> PreferenceBook<R> {
    /// The use cases over `preferences`.
    #[must_use]
    pub fn new(preferences: R, clock: Arc<dyn Clock>) -> Self {
        Self { preferences, clock }
    }

    pub(super) const fn preferences(&self) -> &R {
        &self.preferences
    }

    pub(super) fn clock(&self) -> &dyn Clock {
        self.clock.as_ref()
    }

    /// The person's zone settings.
    ///
    /// # Errors
    ///
    /// When the store fails.
    pub async fn settings(&self, actor: UserId) -> Result<ZoneSettings, PortError> {
        let choice = self.preferences.choice(actor).await?;
        Ok(ZoneSettings::new(choice, self.default_zone().await?))
    }

    /// Chooses a zone or goes back to the default. Choosing what is chosen changes nothing.
    ///
    /// # Errors
    ///
    /// [`WriteError::Stale`] when the choice moved on since the person saw it.
    pub async fn choose(&self, asked: Choosing) -> Result<ZoneSettings, PreferenceRefusal> {
        let current = self.preferences.choice(asked.actor).await?;
        let unchanged = (current.version() == asked.seen).then_some(());
        unchanged.ok_or(WriteError::Stale)?;
        match asked.event(&current) {
            Some(event) => self.append(&asked, event).await,
            None => Ok(()),
        }?;
        Ok(self.settings(asked.actor).await?)
    }

    async fn append(&self, asked: &Choosing, event: PreferenceEvent) -> Result<(), WriteError> {
        let context = EventContext::new(asked.actor, self.clock.now(), asked.correlation);
        let expected = asked
            .seen
            .map_or(ExpectedVersion::NoStream, ExpectedVersion::Exact);
        let change = ChoiceWrite::new(context, expected, event);
        self.preferences.write(change).await
    }

    /// The day it is for the person. A change of zone never takes a day back.
    ///
    /// # Errors
    ///
    /// When the store fails.
    pub async fn today(&self, actor: UserId) -> Result<CalendarDate, PortError> {
        let defaults = self.preferences.defaults().await?;
        let choices = self.preferences.choices(actor).await?;
        let history = ZoneHistory::new(defaults, choices);
        Ok(history.day_at(self.clock.now()))
    }

    /// The server's default, UTC until another is recorded.
    ///
    /// # Errors
    ///
    /// When the store fails.
    pub async fn default_zone(&self) -> Result<TimeZone, PortError> {
        let mut defaults = self.preferences.defaults().await?;
        let latest = defaults.pop();
        Ok(latest.map_or_else(TimeZone::utc, |change| change.zone().clone()))
    }

    /// Records the server's default from now on, unless it is the default already.
    ///
    /// # Errors
    ///
    /// When the store fails.
    pub async fn record_default(&self, zone: TimeZone) -> Result<(), PortError> {
        let current = self.default_zone().await?;
        let changed = (current != zone).then(|| DefaultChange::new(self.clock.now(), zone));
        match changed {
            Some(change) => self.preferences.record_default(change).await,
            None => Ok(()),
        }
    }
}
