//! Every how many weeks or months, and on which day.

use muninn_core::calendar::{CalendarDate, InvalidMonth, InvalidWeek, Month, Week, Weekday};

/// A number outside what a rule takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("a rule does not take that number")]
pub struct InvalidRule;

/// Every how many weeks or months, from 1 to 99.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Interval(u16);

impl Interval {
    /// The largest one, just over eight years of months.
    pub const MOST: u16 = 99;

    /// Every `count`.
    ///
    /// # Errors
    ///
    /// [`InvalidRule`].
    pub fn new(count: u16) -> Result<Self, InvalidRule> {
        let allowed = (1..=Self::MOST).contains(&count);
        allowed.then_some(Self(count)).ok_or(InvalidRule)
    }

    /// The number.
    #[must_use]
    pub const fn get(self) -> u16 {
        self.0
    }
}

/// A day of a month, from 1 to 31.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayOfMonth(u8);

impl DayOfMonth {
    /// Day `day`.
    ///
    /// # Errors
    ///
    /// [`InvalidRule`].
    pub fn new(day: u8) -> Result<Self, InvalidRule> {
        let allowed = (1..=31).contains(&day);
        allowed.then_some(Self(day)).ok_or(InvalidRule)
    }

    /// The number.
    #[must_use]
    pub const fn get(self) -> u8 {
        self.0
    }

    /// This day of `month`, or its last day when it lacks this one.
    fn in_month(self, month: Month) -> Option<CalendarDate> {
        let last = month.last();
        let day = self.0.min(last.day());
        CalendarDate::new(last.year(), last.month(), day).ok()
    }
}

/// Whether a rule counts weeks or months.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    /// ISO weeks.
    Week,
    /// Calendar months.
    Month,
}

/// The week or month an occurrence belongs to. With the recurrence it says which occurrence
/// that is, whatever date the rule gives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Period {
    /// An ISO week.
    Week(Week),
    /// A calendar month.
    Month(Month),
}

impl Period {
    /// The week or month `date` is in.
    #[must_use]
    pub fn containing(unit: Unit, date: CalendarDate) -> Self {
        match unit {
            Unit::Week => Self::Week(Week::containing(date)),
            Unit::Month => Self::Month(Month::containing(date)),
        }
    }

    /// The week or month that follows, `None` past the calendar.
    #[must_use]
    pub fn next(self) -> Option<Self> {
        self.after(Interval(1))
    }

    /// The period `every` periods after this one, `None` past the calendar.
    #[must_use]
    pub fn after(self, every: Interval) -> Option<Self> {
        match self {
            Self::Week(week) => weeks_after(week, every).map(Self::Week),
            Self::Month(month) => months_after(month, every).map(Self::Month),
        }
    }
}

impl std::fmt::Display for Period {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Week(week) => week.fmt(formatter),
            Self::Month(month) => month.fmt(formatter),
        }
    }
}

/// The text is neither a week written `YYYY-Www` nor a month written `YYYY-MM`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("a period is written YYYY-Www or YYYY-MM")]
pub struct InvalidPeriod;

impl std::str::FromStr for Period {
    type Err = InvalidPeriod;

    fn from_str(text: &str) -> Result<Self, InvalidPeriod> {
        let week = text.parse().map(Self::Week);
        let found = week.or_else(|_: InvalidWeek| text.parse().map(Self::Month));
        found.map_err(|_: InvalidMonth| InvalidPeriod)
    }
}

/// The day a rule falls on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FallsOn {
    /// A day of the week.
    Weekday(Weekday),
    /// A day of the month.
    Day(DayOfMonth),
}

/// Every N weeks on a weekday, or every N months on a day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rule {
    every: Interval,
    falls_on: FallsOn,
}

impl Rule {
    /// Every `every` weeks or months, as `on` says which.
    #[must_use]
    pub const fn new(every: Interval, falls_on: FallsOn) -> Self {
        Self { every, falls_on }
    }

    /// Every how many.
    #[must_use]
    pub const fn every(self) -> Interval {
        self.every
    }

    /// On which day.
    #[must_use]
    pub const fn falls_on(self) -> FallsOn {
        self.falls_on
    }

    /// Whether it counts weeks or months.
    #[must_use]
    pub const fn unit(self) -> Unit {
        match self.falls_on {
            FallsOn::Weekday(_) => Unit::Week,
            FallsOn::Day(_) => Unit::Month,
        }
    }

    /// The date it gives `period`, `None` when the period is not of its unit.
    #[must_use]
    pub fn date_in(self, period: Period) -> Option<CalendarDate> {
        match (self.falls_on, period) {
            (FallsOn::Weekday(weekday), Period::Week(week)) => week.day_on(weekday),
            (FallsOn::Day(day), Period::Month(month)) => day.in_month(month),
            (FallsOn::Weekday(_), Period::Month(_)) | (FallsOn::Day(_), Period::Week(_)) => None,
        }
    }

    /// The first date on or after `date` that falls on its day.
    #[must_use]
    pub fn first_from(self, date: CalendarDate) -> Option<CalendarDate> {
        let period = Period::containing(self.unit(), date);
        let within = self.date_in(period).filter(|found| *found >= date);
        within.or_else(|| self.date_in(period.next()?))
    }
}

fn weeks_after(week: Week, every: Interval) -> Option<Week> {
    let days = i32::from(every.get()).checked_mul(7)?;
    week.monday().add_days(days).map(Week::containing)
}

fn months_after(month: Month, every: Interval) -> Option<Month> {
    (0..every.get()).try_fold(month, |reached, _| reached.following())
}
