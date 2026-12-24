//! A point in time and the port that reads it.

use std::fmt;

use super::CalendarDate;

const DAY: i64 = 86_400_000;
const HOUR: i64 = 3_600_000;
const MINUTE: i64 = 60_000;
const SECOND: i64 = 1_000;

/// A UTC instant with millisecond precision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Instant(i64);

impl Instant {
    /// The instant `millis` milliseconds after the Unix epoch.
    #[must_use]
    pub const fn from_unix_millis(millis: i64) -> Self {
        Self(millis)
    }

    /// Milliseconds since the Unix epoch.
    #[must_use]
    pub const fn unix_millis(self) -> i64 {
        self.0
    }

    /// The UTC day it falls on. An instant outside the calendar is on 1970-01-01.
    #[must_use]
    pub fn utc_date(self) -> CalendarDate {
        CalendarDate::from_unix_seconds(self.0.div_euclid(1000))
    }
}

/// RFC 3339 in UTC with milliseconds, `2026-03-10T12:30:05.007Z`.
impl fmt::Display for Instant {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let date = self.utc_date();
        let of_day = self.0.rem_euclid(DAY);
        let (hour, minute) = (of_day.div_euclid(HOUR), of_day.rem_euclid(HOUR));
        let (second, milli) = (minute.rem_euclid(MINUTE), of_day.rem_euclid(SECOND));
        let (minute, second) = (minute.div_euclid(MINUTE), second.div_euclid(SECOND));
        write!(
            formatter,
            "{date}T{hour:02}:{minute:02}:{second:02}.{milli:03}Z"
        )
    }
}

/// Tells the current instant. The implementation reads the system clock, so it lives outside this
/// crate.
pub trait Clock: Send + Sync {
    /// The current instant.
    fn now(&self) -> Instant;
}
