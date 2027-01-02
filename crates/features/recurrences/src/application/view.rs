//! A recurrence as a person reads it.

use muninn_core::calendar::CalendarDate;

use muninn_core::event_store::StreamVersion;

use crate::domain::{Kept, Period, RecurrenceError, RecurrenceKey, RecurrenceProfile, Terms};

/// A recurrence with the next date it gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecurrenceView {
    profile: RecurrenceProfile,
    next: Option<CalendarDate>,
}

impl RecurrenceView {
    pub(super) fn seen_on(profile: RecurrenceProfile, today: CalendarDate) -> Self {
        let next = profile.recurrence().next_date(today);
        Self { profile, next }
    }

    /// The recurrence.
    #[must_use]
    pub const fn profile(&self) -> &RecurrenceProfile {
        &self.profile
    }

    /// The first date from the person's day on, `None` when none is to come.
    #[must_use]
    pub const fn next_date(&self) -> Option<CalendarDate> {
        self.next
    }
}

/// Which recurrence an occurrence is of, and the version that recurrence is at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    key: RecurrenceKey,
    version: StreamVersion,
}

impl Place {
    /// The recurrence.
    #[must_use]
    pub const fn key(self) -> RecurrenceKey {
        self.key
    }

    /// Its version, which a change of the occurrence has to name.
    #[must_use]
    pub const fn version(self) -> StreamVersion {
        self.version
    }
}

/// One occurrence as a person reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OccurrenceView {
    place: Place,
    kept: Kept,
    terms: Terms,
    today: CalendarDate,
}

impl OccurrenceView {
    /// `kept`, an occurrence of `profile`, read on the person's day `today`.
    pub(super) fn reading(
        profile: &RecurrenceProfile,
        kept: Kept,
        today: CalendarDate,
    ) -> Result<Self, RecurrenceError> {
        let terms = profile.recurrence().registers(&kept);
        let terms = terms.ok_or(RecurrenceError::NoOccurrence)?;
        let place = Place {
            key: profile.key(),
            version: profile.version(),
        };
        Ok(Self {
            place,
            kept,
            terms,
            today,
        })
    }

    /// The occurrence of `period` of `profile`, read on the person's day `today`.
    pub(super) fn seen_on(
        profile: &RecurrenceProfile,
        period: Period,
        today: CalendarDate,
    ) -> Result<Self, RecurrenceError> {
        let kept = profile.recurrence().occurrence(period)?;
        Self::reading(profile, kept, today)
    }

    /// Its recurrence.
    #[must_use]
    pub const fn place(&self) -> Place {
        self.place
    }

    /// Where it stands.
    #[must_use]
    pub const fn kept(&self) -> &Kept {
        &self.kept
    }

    /// What it registers: the terms of its recurrence, with the value the person gave it.
    #[must_use]
    pub const fn terms(&self) -> &Terms {
        &self.terms
    }

    /// Whether it is pending and its date is before the person's day.
    #[must_use]
    pub fn is_overdue(&self) -> bool {
        self.kept.is_overdue(self.today)
    }
}
