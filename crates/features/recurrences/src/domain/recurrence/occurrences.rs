//! The occurrences of a recurrence: which ones it has, where each stands and what it accepts.

use std::collections::BTreeSet;

use muninn_core::calendar::CalendarDate;
use muninn_core::occurrence::Confirmation;

use super::anchor::later;
use super::{Recurrence, RecurrenceError};
use crate::domain::{
    Adjustment, EntryId, Kept, Occurrence, Period, Reach, RecurrenceEvent, Terms, Version,
};

/// The last day of `period`.
fn end_of(period: Period) -> CalendarDate {
    match period {
        Period::Week(week) => later(week.monday(), 6),
        Period::Month(month) => month.last(),
    }
}

impl Recurrence {
    /// Whether a date the rule gives on `date` is an occurrence.
    fn reaches(&self, date: CalendarDate) -> bool {
        match self.origin.reach() {
            Reach::FromStart => true,
            Reach::FromToday => date >= self.origin.day(),
        }
    }

    /// Every occurrence scheduled up to `last`, and every one confirmed or skipped, in no
    /// order. A confirmed or skipped one stays, whatever an edit, a pause or the end do to its
    /// date afterwards.
    fn known(&self, last: CalendarDate) -> Vec<Kept> {
        let latest = self.ledger.latest().map(end_of);
        let horizon = latest.map_or(last, |latest| latest.max(last));
        let given = self.given(horizon).into_iter();
        let reached = given.filter(|found| self.reaches(found.date()));
        let kept = |found: Occurrence| Kept::new(found, self.ledger.record(found.period()));
        let scheduled: Vec<Kept> = reached.map(kept).collect();
        let listed: BTreeSet<Period> = scheduled.iter().map(Kept::period).collect();
        let settled = self.ledger.settled();
        let settled = settled.filter(|found| !listed.contains(&found.period()));
        let settled: Vec<Kept> = settled.collect();
        scheduled.into_iter().chain(settled).collect()
    }

    /// The occurrences whose date `wanted` accepts, oldest first.
    fn chosen(&self, last: CalendarDate, wanted: impl Fn(&Kept) -> bool) -> Vec<Kept> {
        let known = self.known(last).into_iter();
        let mut chosen: Vec<Kept> = known.filter(wanted).collect();
        chosen.sort_by_key(|found| (found.date(), found.period()));
        chosen
    }

    /// The occurrences dated from `first` to `last`, both included, oldest first.
    #[must_use]
    pub fn occurrences(&self, first: CalendarDate, last: CalendarDate) -> Vec<Kept> {
        self.chosen(last, |found| (first..=last).contains(&found.date()))
    }

    /// The pending occurrences dated up to `last`, oldest first: the overdue ones, however
    /// old, and those to come.
    #[must_use]
    pub fn pending(&self, last: CalendarDate) -> Vec<Kept> {
        let pending = |found: &Kept| found.standing().is_pending() && found.date() <= last;
        self.chosen(last, pending)
    }

    /// The occurrences that are overdue on `today`, oldest first.
    #[must_use]
    pub fn overdue(&self, today: CalendarDate) -> Vec<Kept> {
        self.chosen(today, |found| found.is_overdue(today))
    }

    /// The occurrence of `period`.
    ///
    /// # Errors
    ///
    /// [`RecurrenceError::NoOccurrence`].
    pub fn occurrence(&self, period: Period) -> Result<Kept, RecurrenceError> {
        let mut known = self.known(end_of(period)).into_iter();
        let found = known.find(|found| found.period() == period);
        found.ok_or(RecurrenceError::NoOccurrence)
    }

    /// What `occurrence` registers before any adjustment: the terms in force on its scheduled
    /// date.
    #[must_use]
    pub fn terms_of(&self, occurrence: &Kept) -> Option<&Terms> {
        let date = occurrence.scheduled();
        let mut versions = self.versions.0.iter().rev();
        let current = versions.find(|version| version.span().from() <= date);
        let version = current.or_else(|| self.versions.0.first());
        version.map(Version::plan).map(crate::domain::Plan::terms)
    }

    /// What `occurrence` registers: those terms, with the value the person gave it.
    #[must_use]
    pub fn registers(&self, occurrence: &Kept) -> Option<Terms> {
        let terms = self.terms_of(occurrence)?.clone();
        let adjusted = occurrence.adjustment().and_then(Adjustment::amount);
        let value = adjusted.unwrap_or_else(|| terms.value());
        Some(terms.valued(value))
    }

    /// The week or month of the occurrence that `entry` confirms.
    #[must_use]
    pub fn confirmed_by(&self, entry: EntryId) -> Option<Period> {
        self.ledger.confirmed_by(entry)
    }

    /// The event of `entry` confirming the occurrence of `period`, `None` when that entry
    /// already confirms it.
    ///
    /// # Errors
    ///
    /// [`RecurrenceError::NoOccurrence`], [`RecurrenceError::OccurrenceConfirmed`] by another
    /// entry, or [`RecurrenceError::OccurrenceSkipped`].
    pub fn confirm(
        &self,
        period: Period,
        entry: EntryId,
    ) -> Result<Option<RecurrenceEvent>, RecurrenceError> {
        let found = self.occurrence(period)?;
        let occurrence = Occurrence::new(period, found.date());
        let confirmed = RecurrenceEvent::OccurrenceConfirmed { occurrence, entry };
        Ok(match found.standing().confirm(entry)? {
            Confirmation::New(_) => Some(confirmed),
            Confirmation::Repeated => None,
        })
    }

    /// The event of `entry`, which confirms the occurrence of `period`, being voided.
    ///
    /// # Errors
    ///
    /// [`RecurrenceError::NoOccurrence`] or [`RecurrenceError::OccurrenceNotConfirmed`].
    pub fn void_entry(
        &self,
        period: Period,
        entry: EntryId,
    ) -> Result<RecurrenceEvent, RecurrenceError> {
        self.occurrence(period)?.standing().void(entry)?;
        Ok(RecurrenceEvent::OccurrenceEntryVoided { period, entry })
    }

    /// The event of giving the occurrence of `period` a value, a date or both of its own,
    /// instead of any it had.
    ///
    /// # Errors
    ///
    /// [`RecurrenceError::NoOccurrence`], [`RecurrenceError::OccurrenceConfirmed`],
    /// [`RecurrenceError::OccurrenceSkipped`] or [`RecurrenceError::AdjustedCurrency`].
    pub fn adjust(
        &self,
        period: Period,
        adjustment: Adjustment,
    ) -> Result<RecurrenceEvent, RecurrenceError> {
        let found = self.occurrence(period)?;
        found.standing().adjustable()?;
        let held = self
            .terms_of(&found)
            .map(|terms| terms.value().money().currency());
        let asked = adjustment.amount().map(|amount| amount.money().currency());
        let same = asked.is_none() || asked == held;
        same.then_some(())
            .ok_or(RecurrenceError::AdjustedCurrency)?;
        Ok(RecurrenceEvent::OccurrenceAdjusted { period, adjustment })
    }

    /// The event of the occurrence of `period` following its recurrence again, `None` when it
    /// already does.
    ///
    /// # Errors
    ///
    /// The same as [`Self::adjust`].
    pub fn unadjust(&self, period: Period) -> Result<Option<RecurrenceEvent>, RecurrenceError> {
        let found = self.occurrence(period)?;
        found.standing().adjustable()?;
        let removed = RecurrenceEvent::OccurrenceAdjustmentRemoved(period);
        Ok(found.adjustment().map(|_| removed))
    }

    /// The event of skipping the occurrence of `period`.
    ///
    /// # Errors
    ///
    /// [`RecurrenceError::NoOccurrence`], [`RecurrenceError::OccurrenceConfirmed`] or
    /// [`RecurrenceError::OccurrenceSkipped`].
    pub fn skip(&self, period: Period) -> Result<RecurrenceEvent, RecurrenceError> {
        let found = self.occurrence(period)?;
        found.standing().skip()?;
        let skipped = vec![Occurrence::new(period, found.date())];
        Ok(RecurrenceEvent::OccurrencesSkipped(skipped))
    }

    /// The event of skipping every occurrence that is overdue on `today`, `None` when none is.
    #[must_use]
    pub fn skip_overdue(&self, today: CalendarDate) -> Option<RecurrenceEvent> {
        let overdue = self.overdue(today).into_iter();
        let skipped: Vec<Occurrence> = overdue
            .map(|found| Occurrence::new(found.period(), found.date()))
            .collect();
        let any = !skipped.is_empty();
        any.then_some(RecurrenceEvent::OccurrencesSkipped(skipped))
    }

    /// The event of taking back the skip of the occurrence of `period` on the person's day
    /// `today`.
    ///
    /// # Errors
    ///
    /// [`RecurrenceError::NoOccurrence`] or [`RecurrenceError::OccurrenceNotSkipped`].
    pub fn undo_skip(
        &self,
        period: Period,
        today: CalendarDate,
    ) -> Result<RecurrenceEvent, RecurrenceError> {
        self.occurrence(period)?.standing().undo_skip()?;
        let day = today;
        Ok(RecurrenceEvent::OccurrenceSkipUndone { period, day })
    }
}
