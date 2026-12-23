//! A point in time and the port that reads it.

use super::CalendarDate;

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

/// Tells the current instant. The implementation reads the system clock, so it lives outside this
/// crate.
pub trait Clock: Send + Sync {
    /// The current instant.
    fn now(&self) -> Instant;
}
