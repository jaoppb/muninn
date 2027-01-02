//! A day on the calendar, without a time zone of its own.

use std::fmt;
use std::str::FromStr;

use jiff::civil::{Date, Weekday};
use jiff::tz::Offset;
use jiff::{Span, Timestamp};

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
        i16::try_from(year)
            .ok()
            .zip(i8::try_from(month).ok())
            .zip(i8::try_from(day).ok())
            .and_then(|((year, month), day)| Date::new(year, month, day).ok())
            .and_then(Self::within)
            .ok_or(DateError::OutOfRange)
    }

    /// The day `seconds` after the Unix epoch falls on, or 1970-01-01 when it is outside the
    /// calendar.
    pub(crate) fn from_unix_seconds(seconds: i64) -> Self {
        Timestamp::from_second(seconds)
            .ok()
            .and_then(|found| Self::within(Offset::UTC.to_datetime(found).date()))
            .unwrap_or_else(Self::epoch)
    }

    pub(super) const fn epoch() -> Self {
        Self(Date::constant(1970, 1, 1))
    }

    pub(super) fn within(date: Date) -> Option<Self> {
        (0..=9999).contains(&date.year()).then_some(Self(date))
    }

    /// The date `days` after this one, before it when negative. `None` outside the calendar.
    #[must_use]
    pub fn add_days(self, days: i32) -> Option<Self> {
        let span = Span::new().try_days(days).ok()?;
        self.0.checked_add(span).ok().and_then(Self::within)
    }

    /// Whether it is a Saturday or a Sunday.
    #[must_use]
    pub fn is_weekend(self) -> bool {
        matches!(self.0.weekday(), Weekday::Saturday | Weekday::Sunday)
    }

    /// Its day of the week.
    #[must_use]
    pub fn weekday(self) -> super::Weekday {
        let found = usize::try_from(self.0.weekday().to_monday_zero_offset());
        let named = found.ok().and_then(|from| super::Weekday::ALL.get(from));
        named.copied().unwrap_or(super::Weekday::Monday)
    }

    /// Writes the year and number of its ISO week, as `2027-W09`.
    pub(super) fn write_iso_week(self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let week = self.0.iso_week_date();
        write!(formatter, "{:04}-W{:02}", week.year(), week.week())
    }

    /// The year.
    #[must_use]
    pub fn year(self) -> u16 {
        u16::try_from(self.0.year()).unwrap_or_default()
    }

    /// The month, 1 to 12.
    #[must_use]
    pub fn month(self) -> u8 {
        u8::try_from(self.0.month()).unwrap_or_default()
    }

    /// The day of the month, from 1.
    #[must_use]
    pub fn day(self) -> u8 {
        u8::try_from(self.0.day()).unwrap_or_default()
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
