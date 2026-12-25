//! A calendar month, without a time zone.

use std::fmt;
use std::str::FromStr;

use super::CalendarDate;

/// The text is not `YYYY-MM`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("a month is written YYYY-MM")]
pub struct InvalidMonth;

/// One month, written `YYYY-MM`. It is held as its first day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Month(CalendarDate);

impl Month {
    /// The month `date` is in.
    #[must_use]
    pub fn containing(date: CalendarDate) -> Self {
        Self(CalendarDate::new(date.year(), date.month(), 1).unwrap_or(date))
    }

    /// The month after it, `None` past the calendar.
    #[must_use]
    pub fn following(self) -> Option<Self> {
        self.last().add_days(1).map(Self::containing)
    }

    /// Its first day.
    #[must_use]
    pub const fn first(self) -> CalendarDate {
        self.0
    }

    /// Its last day.
    #[must_use]
    pub fn last(self) -> CalendarDate {
        let (year, month) = (self.0.year(), self.0.month());
        let mut days = (28..=31).rev();
        days.find_map(|day| CalendarDate::new(year, month, day).ok())
            .unwrap_or(self.0)
    }
}

impl FromStr for Month {
    type Err = InvalidMonth;

    fn from_str(text: &str) -> Result<Self, InvalidMonth> {
        let first: Result<CalendarDate, _> = format!("{text}-01").parse();
        first.map(Self).map_err(|_| InvalidMonth)
    }
}

impl fmt::Display for Month {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:04}-{:02}", self.0.year(), self.0.month())
    }
}
