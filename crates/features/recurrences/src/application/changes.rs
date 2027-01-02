//! The changes of a declared recurrence.

use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::{Aggregate as _, ExpectedVersion};

use super::references::Asked;
use super::{
    PortError, RecurrenceBook, RecurrenceBookPorts, RecurrenceChange, RecurrenceRefusal,
    RecurrenceView, Recurrences as _, Today as _, WriteError,
};
use crate::domain::{
    EditRequest, Plan, Recurrence, RecurrenceError, RecurrenceEvent, RecurrenceProfile, Version,
};

/// A recurrence and what is about to happen to it.
struct Happening {
    current: RecurrenceProfile,
    event: RecurrenceEvent,
    today: CalendarDate,
}

impl<P: RecurrenceBookPorts> RecurrenceBook<P> {
    /// Replaces values and rule from a chosen day on.
    ///
    /// # Errors
    ///
    /// When there is no such recurrence, it changed meanwhile or refuses the edit.
    pub async fn edit(
        &self,
        change: RecurrenceChange,
        edit: EditRequest,
    ) -> Result<RecurrenceView, RecurrenceRefusal> {
        let current = self.current(change).await?;
        let owner = current.key().owner();
        let latest = current.recurrence().latest().map(Version::plan);
        let asked = Asked::new(owner, edit.plan().terms());
        let asked = asked.keeping(latest.map(Plan::terms));
        asked.check(self.outside().catalog()).await?;
        let today = self.outside().today().today(owner).await?;
        let event = current.recurrence().edit(edit)?;
        let happening = Happening {
            current,
            event,
            today,
        };
        self.record(change, happening).await
    }

    /// Stops the dates from the person's day on.
    ///
    /// # Errors
    ///
    /// When there is no such recurrence, it changed meanwhile, is paused or has ended.
    pub async fn pause(
        &self,
        change: RecurrenceChange,
    ) -> Result<RecurrenceView, RecurrenceRefusal> {
        self.decide(change, Recurrence::pause).await
    }

    /// Gives dates again from the person's day on.
    ///
    /// # Errors
    ///
    /// When there is no such recurrence, it changed meanwhile, is not paused or has ended.
    pub async fn resume(
        &self,
        change: RecurrenceChange,
    ) -> Result<RecurrenceView, RecurrenceRefusal> {
        self.decide(change, Recurrence::resume).await
    }

    /// Stops the dates from the person's day on, for good.
    ///
    /// # Errors
    ///
    /// When there is no such recurrence, it changed meanwhile or has ended.
    pub async fn end(&self, change: RecurrenceChange) -> Result<RecurrenceView, RecurrenceRefusal> {
        self.decide(change, Recurrence::end).await
    }

    async fn decide(
        &self,
        change: RecurrenceChange,
        decision: fn(&Recurrence, CalendarDate) -> Result<RecurrenceEvent, RecurrenceError>,
    ) -> Result<RecurrenceView, RecurrenceRefusal> {
        let current = self.current(change).await?;
        let today = self.outside().today().today(current.key().owner()).await?;
        let event = decision(current.recurrence(), today)?;
        let happening = Happening {
            current,
            event,
            today,
        };
        self.record(change, happening).await
    }

    /// The recurrence, if it is still at the version the person saw.
    async fn current(
        &self,
        change: RecurrenceChange,
    ) -> Result<RecurrenceProfile, RecurrenceRefusal> {
        let profile = self.profile(change.request().key()).await?;
        let unchanged = profile.version() == change.seen();
        unchanged.then_some(()).ok_or(WriteError::Stale)?;
        Ok(profile)
    }

    async fn record(
        &self,
        change: RecurrenceChange,
        happening: Happening,
    ) -> Result<RecurrenceView, RecurrenceRefusal> {
        let Happening {
            current,
            event,
            today,
        } = happening;
        let state = Some(current.recurrence().clone());
        let recurrence = Recurrence::apply(state, &event)?;
        let write = self.change(change.request(), event);
        let expected = ExpectedVersion::Exact(change.seen());
        self.store().write(write.expecting(expected)).await?;
        let version = change.seen().advanced_by(1);
        let version = version.ok_or_else(|| PortError::Failed("the stream is full".into()))?;
        let profile = RecurrenceProfile::new(current.key(), recurrence, version);
        Ok(RecurrenceView::seen_on(profile, today))
    }
}
