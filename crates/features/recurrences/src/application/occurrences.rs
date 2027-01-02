//! The occurrences of a person's recurrences: read them, adjust them, skip them.

use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::NonEmpty;
use muninn_core::ids::UserId;

use super::changes::Happening;
use super::{
    DateRange, OccurrenceChange, OccurrenceView, RecurrenceBook, RecurrenceBookPorts,
    RecurrenceChange, RecurrenceRefusal, RecurrenceView, Recurrences as _, Today as _,
};
use crate::domain::{
    Adjustment, Kept, Period, Recurrence, RecurrenceError, RecurrenceEvent, RecurrenceKey,
    RecurrenceProfile,
};

/// The event a change of an occurrence gives, `None` when it changes nothing.
type Decided = Result<Option<RecurrenceEvent>, RecurrenceError>;

/// How far ahead the list of what is to come looks when the person does not say.
pub const DEFAULT_DAYS: u16 = 30;
/// The furthest it looks.
pub const MAX_DAYS: u16 = 366;

/// The occurrences of `profile` in `kept`, read on `today`.
fn views(
    profile: &RecurrenceProfile,
    kept: Vec<Kept>,
    today: CalendarDate,
) -> Result<Vec<OccurrenceView>, RecurrenceError> {
    let views = kept.into_iter();
    let views = views.map(|found| OccurrenceView::reading(profile, found, today));
    views.collect()
}

/// Where an occurrence stands in the list of what is to come: oldest first.
fn place(view: &OccurrenceView) -> impl Ord + use<> {
    let key = view.place().key();
    (
        view.kept().date(),
        key.recurrence_id(),
        view.kept().period(),
    )
}

impl<P: RecurrenceBookPorts> RecurrenceBook<P> {
    /// The occurrences of one recurrence dated in `range`, oldest first: pending, confirmed
    /// and skipped.
    ///
    /// # Errors
    ///
    /// When there is no such recurrence.
    pub async fn occurrences(
        &self,
        key: RecurrenceKey,
        range: DateRange,
    ) -> Result<Vec<OccurrenceView>, RecurrenceRefusal> {
        let profile = self.profile(key).await?;
        let today = self.day_of(&profile).await?;
        let kept = profile
            .recurrence()
            .occurrences(range.first(), range.last());
        Ok(views(&profile, kept, today)?)
    }

    /// One occurrence.
    ///
    /// # Errors
    ///
    /// When there is no such recurrence or it has no occurrence in `period`.
    pub async fn occurrence(
        &self,
        key: RecurrenceKey,
        period: Period,
    ) -> Result<OccurrenceView, RecurrenceRefusal> {
        let profile = self.profile(key).await?;
        let today = self.day_of(&profile).await?;
        Ok(OccurrenceView::seen_on(&profile, period, today)?)
    }

    /// What `owner` has to look at: every overdue occurrence, however old, then the pending
    /// ones of the next `days` days, oldest first.
    ///
    /// # Errors
    ///
    /// When a store fails.
    pub async fn upcoming(
        &self,
        owner: UserId,
        days: u16,
    ) -> Result<Vec<OccurrenceView>, RecurrenceRefusal> {
        let today = self.outside().today().today(owner).await?;
        let last = today.add_days(i32::from(days.min(MAX_DAYS)));
        let last = last.unwrap_or(today);
        let profiles = self.store().all(owner).await?;
        let found = profiles.iter();
        let found = found.map(|profile| views(profile, profile.recurrence().pending(last), today));
        let found: Result<Vec<Vec<OccurrenceView>>, RecurrenceError> = found.collect();
        let mut found: Vec<OccurrenceView> = found?.into_iter().flatten().collect();
        found.sort_by_key(place);
        Ok(found)
    }

    /// Gives an occurrence a value, a date or both of its own, instead of any it had.
    ///
    /// # Errors
    ///
    /// When there is no such occurrence, its recurrence changed meanwhile, it is confirmed
    /// or skipped, or the value is in another currency.
    pub async fn adjust(
        &self,
        change: OccurrenceChange,
        adjustment: Adjustment,
    ) -> Result<OccurrenceView, RecurrenceRefusal> {
        let period = change.period();
        let adjust = move |found: &Recurrence, _| found.adjust(period, adjustment).map(Some);
        self.turn(change, adjust).await
    }

    /// Makes an occurrence follow its recurrence again.
    ///
    /// # Errors
    ///
    /// When there is no such occurrence, its recurrence changed meanwhile, or it is confirmed
    /// or skipped.
    pub async fn unadjust(
        &self,
        change: OccurrenceChange,
    ) -> Result<OccurrenceView, RecurrenceRefusal> {
        let period = change.period();
        self.turn(change, move |found, _| found.unadjust(period))
            .await
    }

    /// Skips an occurrence: no entry, and it is no longer pending.
    ///
    /// # Errors
    ///
    /// When there is no such occurrence, its recurrence changed meanwhile, or it is confirmed
    /// or skipped.
    pub async fn skip(
        &self,
        change: OccurrenceChange,
    ) -> Result<OccurrenceView, RecurrenceRefusal> {
        let period = change.period();
        self.turn(change, move |found, _| found.skip(period).map(Some))
            .await
    }

    /// Takes a skip back: the occurrence is pending again.
    ///
    /// # Errors
    ///
    /// When there is no such occurrence, its recurrence changed meanwhile, or it is not
    /// skipped.
    pub async fn undo_skip(
        &self,
        change: OccurrenceChange,
    ) -> Result<OccurrenceView, RecurrenceRefusal> {
        let period = change.period();
        let undo = move |found: &Recurrence, today| found.undo_skip(period, today).map(Some);
        self.turn(change, undo).await
    }

    /// Skips every overdue occurrence of one recurrence at once.
    ///
    /// # Errors
    ///
    /// When there is no such recurrence or it changed meanwhile.
    pub async fn skip_overdue(
        &self,
        change: RecurrenceChange,
    ) -> Result<RecurrenceView, RecurrenceRefusal> {
        let current = self.current(change).await?;
        let today = self.day_of(&current).await?;
        let skipped = current.recurrence().skip_overdue(today);
        let profile = self.settle(change, Decision::new(current, skipped)).await?;
        Ok(RecurrenceView::seen_on(profile, today))
    }

    async fn turn(
        &self,
        change: OccurrenceChange,
        decision: impl FnOnce(&Recurrence, CalendarDate) -> Decided + Send,
    ) -> Result<OccurrenceView, RecurrenceRefusal> {
        let current = self.current(change.change()).await?;
        let today = self.day_of(&current).await?;
        let decided = decision(current.recurrence(), today)?;
        let decision = Decision::new(current, decided);
        let profile = self.settle(change.change(), decision).await?;
        Ok(OccurrenceView::seen_on(&profile, change.period(), today)?)
    }

    /// Records `decided`, when there is anything to record.
    async fn settle(
        &self,
        change: RecurrenceChange,
        decision: Decision,
    ) -> Result<RecurrenceProfile, RecurrenceRefusal> {
        let Decision { current, event } = decision;
        match event {
            Some(event) => self.record(change, happening(current, event)).await,
            None => Ok(current),
        }
    }
}

/// A recurrence and the event a change of it gives, none when it changes nothing.
struct Decision {
    current: RecurrenceProfile,
    event: Option<RecurrenceEvent>,
}

impl Decision {
    const fn new(current: RecurrenceProfile, event: Option<RecurrenceEvent>) -> Self {
        Self { current, event }
    }
}

fn happening(current: RecurrenceProfile, event: RecurrenceEvent) -> Happening {
    Happening::new(current, NonEmpty::new(event))
}
