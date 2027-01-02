//! The days a list of dates covers.

use muninn_core::calendar::CalendarDate;

/// The most days one list covers: five years.
const MOST_DAYS: i32 = 1830;

/// From a first day to a last one, both included.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateRange {
    first: CalendarDate,
    last: CalendarDate,
}

impl DateRange {
    /// `first` to `last`, `None` when they are out of order or too far apart.
    #[must_use]
    pub fn new(first: CalendarDate, last: CalendarDate) -> Option<Self> {
        let beyond = first.add_days(MOST_DAYS);
        let short = beyond.is_none_or(|beyond| last < beyond);
        (first <= last && short).then_some(Self { first, last })
    }

    /// The first day.
    #[must_use]
    pub const fn first(self) -> CalendarDate {
        self.first
    }

    /// The last day.
    #[must_use]
    pub const fn last(self) -> CalendarDate {
        self.last
    }
}
