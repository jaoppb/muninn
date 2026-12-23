//! A day on the calendar, without a time zone.

use std::fmt;
use std::str::FromStr;

use time::{Date, Month, OffsetDateTime};

/// Why a calendar date was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum DateError {
    /// The text is not `YYYY-MM-DD`.
    #[error("a date is written YYYY-MM-DD")]
    Malformed,
    /// The year, month and day name no day between year 0 and year 9999.
    #[error("no such calendar date")]
    OutOfRange,
}

/// A calendar date between year 0 and year 9999, written `YYYY-MM-DD`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CalendarDate(Date);

impl CalendarDate {
    /// The date of this year, month (1 to 12) and day.
    ///
    /// # Errors
    ///
    /// [`DateError::OutOfRange`] when there is no such day.
    pub fn new(year: u16, month: u8, day: u8) -> Result<Self, DateError> {
        let month = Month::try_from(month).map_err(|_| DateError::OutOfRange)?;
        Date::from_calendar_date(i32::from(year), month, day)
            .ok()
            .filter(|_| year <= 9999)
            .map(Self)
            .ok_or(DateError::OutOfRange)
    }

    /// The day `seconds` after the Unix epoch falls on, or 1970-01-01 when it is outside the
    /// calendar.
    pub(crate) fn from_unix_seconds(seconds: i64) -> Self {
        let found = OffsetDateTime::from_unix_timestamp(seconds)
            .map(OffsetDateTime::date)
            .ok()
            .filter(|date| (0..=9999).contains(&date.year()));
        Self(found.unwrap_or(OffsetDateTime::UNIX_EPOCH.date()))
    }

    /// The date `days` after this one, before it when negative. `None` outside the calendar.
    #[must_use]
    pub fn add_days(self, days: i32) -> Option<Self> {
        let found = self.0.checked_add(time::Duration::days(i64::from(days)))?;
        (0..=9999).contains(&found.year()).then_some(Self(found))
    }

    /// Whether it is a Saturday or a Sunday.
    #[must_use]
    pub const fn is_weekend(self) -> bool {
        matches!(
            self.0.weekday(),
            time::Weekday::Saturday | time::Weekday::Sunday
        )
    }

    /// The year.
    #[must_use]
    pub fn year(self) -> u16 {
        u16::try_from(self.0.year()).unwrap_or_default()
    }

    /// The month, 1 to 12.
    #[must_use]
    pub fn month(self) -> u8 {
        u8::from(self.0.month())
    }

    /// The day of the month, from 1.
    #[must_use]
    pub const fn day(self) -> u8 {
        self.0.day()
    }
}

fn digits<T: FromStr>(text: &str, width: usize) -> Result<T, DateError> {
    Some(text)
        .filter(|part| part.len() == width && part.bytes().all(|byte| byte.is_ascii_digit()))
        .and_then(|part| part.parse().ok())
        .ok_or(DateError::Malformed)
}

impl FromStr for CalendarDate {
    type Err = DateError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (year, rest) = text.split_once('-').ok_or(DateError::Malformed)?;
        let (month, day) = rest.split_once('-').ok_or(DateError::Malformed)?;
        Self::new(digits(year, 4)?, digits(month, 2)?, digits(day, 2)?)
    }
}

impl fmt::Display for CalendarDate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (year, month, day) = (self.year(), self.month(), self.day());
        write!(formatter, "{year:04}-{month:02}-{day:02}")
    }
}
