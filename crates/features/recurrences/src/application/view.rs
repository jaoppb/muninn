//! A recurrence as a person reads it.

use muninn_core::calendar::CalendarDate;

use crate::domain::RecurrenceProfile;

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
