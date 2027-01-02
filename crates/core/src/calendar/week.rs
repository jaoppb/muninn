//! Days of the week and ISO weeks, which start on a Monday.

use std::fmt;
use std::str::FromStr;

use super::CalendarDate;

/// A day of the week.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Weekday {
    /// The first day of an ISO week.
    Monday,
    /// The second day.
    Tuesday,
    /// The third day.
    Wednesday,
    /// The fourth day.
    Thursday,
    /// The fifth day.
    Friday,
    /// The sixth day.
    Saturday,
    /// The last day of an ISO week.
    Sunday,
}

impl Weekday {
    /// Every day, Monday first.
    pub const ALL: [Self; 7] = [
        Self::Monday,
        Self::Tuesday,
        Self::Wednesday,
        Self::Thursday,
        Self::Friday,
        Self::Saturday,
        Self::Sunday,
    ];

    /// How many days after Monday it is.
    #[must_use]
    pub const fn from_monday(self) -> i32 {
        match self {
            Self::Monday => 0,
            Self::Tuesday => 1,
            Self::Wednesday => 2,
            Self::Thursday => 3,
            Self::Friday => 4,
            Self::Saturday => 5,
            Self::Sunday => 6,
        }
    }
}

/// The text is not an ISO week written `YYYY-Www`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("a week is written YYYY-Www")]
pub struct InvalidWeek;

/// One ISO week, Monday to Sunday, written `YYYY-Www`. It is held as its Monday.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Week(CalendarDate);

impl Week {
    /// The week `date` is in. In the first days of year 0, `date` stands for its Monday.
    #[must_use]
    pub fn containing(date: CalendarDate) -> Self {
        let back = date.weekday().from_monday().checked_neg();
        Self(back.and_then(|days| date.add_days(days)).unwrap_or(date))
    }

    /// Its Monday.
    #[must_use]
    pub const fn monday(self) -> CalendarDate {
        self.0
    }

    /// The day of this week that falls on `weekday`, `None` past the calendar.
    #[must_use]
    pub fn day_on(self, weekday: Weekday) -> Option<CalendarDate> {
        self.0.add_days(weekday.from_monday())
    }
}

impl fmt::Display for Week {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.write_iso_week(formatter)
    }
}

/// The week numbered `week` of the ISO year `year`. The fourth of January is always in week 1.
fn numbered(year: &str, week: &str) -> Option<Week> {
    let fourth = CalendarDate::new(year.parse().ok()?, 1, 4).ok()?;
    let weeks: i32 = week.parse::<u8>().ok()?.into();
    let days = weeks.checked_sub(1)?.checked_mul(7)?;
    Week::containing(fourth).monday().add_days(days).map(Week)
}

impl FromStr for Week {
    type Err = InvalidWeek;

    fn from_str(text: &str) -> Result<Self, InvalidWeek> {
        let parts = text.split_once("-W");
        let found = parts.and_then(|(year, week)| numbered(year, week));
        found
            .filter(|week| week.to_string() == text)
            .ok_or(InvalidWeek)
    }
}
