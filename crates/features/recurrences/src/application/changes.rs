//! The changes of a declared recurrence.

use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::{Aggregate as _, ExpectedVersion, NonEmpty};

use super::references::Asked;
use super::{
    PortError, RecurrenceBook, RecurrenceBookPorts, RecurrenceChange, RecurrenceRefusal,
    RecurrenceView, Recurrences as _, Today as _, WriteError,
};
use crate::domain::{
    EditRequest, Overdue, Plan, Recurrence, RecurrenceError, RecurrenceEvent, RecurrenceProfile,
    Stop, Version,
};

/// What pausing and ending have in common.
type Stopping = fn(&Recurrence, Stop) -> Result<NonEmpty<RecurrenceEvent>, RecurrenceError>;

/// A recurrence and what is about to happen to it.
pub(super) struct Happening {
    current: RecurrenceProfile,
    events: NonEmpty<RecurrenceEvent>,
}

impl Happening {
    pub(super) const fn new(current: RecurrenceProfile, events: NonEmpty<RecurrenceEvent>) -> Self {
        Self { current, events }
    }

    /// The recurrence after the events, at the version they leave it.
    pub(super) fn after(&self) -> Result<RecurrenceProfile, RecurrenceRefusal> {
        let before = self.current.recurrence().clone();
        let mut events = self.events.iter();
        let recurrence =
            events.try_fold(before, |state, event| Recurrence::apply(Some(state), event))?;
        let count = u64::try_from(self.events.iter().count()).ok();
        let version = count.and_then(|count| self.current.version().advanced_by(count));
        let version = version.ok_or_else(|| PortError::Failed("the stream is full".into()))?;
        Ok(RecurrenceProfile::new(
            self.current.key(),
            recurrence,
            version,
        ))
    }

    pub(super) fn into_events(self) -> NonEmpty<RecurrenceEvent> {
        self.events
    }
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
        let happening = Happening::new(current, NonEmpty::new(event));
        let profile = self.record(change, happening).await?;
        Ok(RecurrenceView::seen_on(profile, today))
    }

    /// Stops the dates from the person's day on. `overdue` says what happens to the overdue
    /// occurrences, and has to when there is any.
    ///
    /// # Errors
    ///
    /// When there is no such recurrence, it changed meanwhile, is paused, has ended or has
    /// overdue occurrences and no choice for them.
    pub async fn pause(
        &self,
        change: RecurrenceChange,
        overdue: Option<Overdue>,
    ) -> Result<RecurrenceView, RecurrenceRefusal> {
        self.stop(change, stopping(Recurrence::pause, overdue))
            .await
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
        let current = self.current(change).await?;
        let today = self.day_of(&current).await?;
        let event = current.recurrence().resume(today)?;
        let happening = Happening::new(current, NonEmpty::new(event));
        let profile = self.record(change, happening).await?;
        Ok(RecurrenceView::seen_on(profile, today))
    }

    /// Stops the dates from the person's day on, for good. `overdue` as in [`Self::pause`].
    ///
    /// # Errors
    ///
    /// When there is no such recurrence, it changed meanwhile, has ended or has overdue
    /// occurrences and no choice for them.
    pub async fn end(
        &self,
        change: RecurrenceChange,
        overdue: Option<Overdue>,
    ) -> Result<RecurrenceView, RecurrenceRefusal> {
        self.stop(change, stopping(Recurrence::end, overdue)).await
    }

    async fn stop(
        &self,
        change: RecurrenceChange,
        stopping: impl FnOnce(&Recurrence, CalendarDate) -> StopResult + Send,
    ) -> Result<RecurrenceView, RecurrenceRefusal> {
        let current = self.current(change).await?;
        let today = self.day_of(&current).await?;
        let events = stopping(current.recurrence(), today)?;
        let profile = self.record(change, Happening::new(current, events)).await?;
        Ok(RecurrenceView::seen_on(profile, today))
    }

    /// The day of the person who has `current`.
    pub(super) async fn day_of(
        &self,
        current: &RecurrenceProfile,
    ) -> Result<CalendarDate, RecurrenceRefusal> {
        let today = self.outside().today();
        Ok(today.today(current.key().owner()).await?)
    }

    /// The recurrence, if it is still at the version the person saw.
    pub(super) async fn current(
        &self,
        change: RecurrenceChange,
    ) -> Result<RecurrenceProfile, RecurrenceRefusal> {
        let profile = self.profile(change.request().key()).await?;
        let unchanged = profile.version() == change.seen();
        unchanged.then_some(()).ok_or(WriteError::Stale)?;
        Ok(profile)
    }

    /// Appends the events and gives the recurrence as they leave it.
    pub(super) async fn record(
        &self,
        change: RecurrenceChange,
        happening: Happening,
    ) -> Result<RecurrenceProfile, RecurrenceRefusal> {
        let profile = happening.after()?;
        let write = self.change(change.request(), happening.into_events());
        let expected = ExpectedVersion::Exact(change.seen());
        self.store().write(write.expecting(expected)).await?;
        Ok(profile)
    }
}

type StopResult = Result<NonEmpty<RecurrenceEvent>, RecurrenceError>;

/// `decision` on a day, with the choice for the overdue occurrences.
fn stopping(
    decision: Stopping,
    overdue: Option<Overdue>,
) -> impl FnOnce(&Recurrence, CalendarDate) -> StopResult + Send {
    move |recurrence, today| decision(recurrence, Stop::from_day(today).with(overdue))
}
