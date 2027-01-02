//! The JSON of a rule and of when it stops.

use muninn_core::calendar::{CalendarDate, Weekday};
use muninn_shared::http::{ErrorCode, Failure};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::domain::{DayOfMonth, FallsOn, Interval, Limit, Rule, Times};

/// A day of the week.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum WeekdayName {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

/// Every N weeks on a weekday, or every N months on a day. A day a month lacks falls on its
/// last one.
#[derive(Deserialize, Serialize, ToSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum RuleBody {
    Week {
        /// 1 to 99.
        #[schema(minimum = 1, maximum = 99)]
        every: u16,
        weekday: WeekdayName,
    },
    Month {
        /// 1 to 99.
        #[schema(minimum = 1, maximum = 99)]
        every: u16,
        /// 1 to 31.
        #[schema(minimum = 1, maximum = 31)]
        day: u8,
    },
}

/// When it stops by itself: after a date, which it may still fall on, or after a number of
/// dates.
#[derive(Deserialize, Serialize, ToSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum LimitBody {
    Until {
        /// `YYYY-MM-DD`.
        until: String,
    },
    Times {
        /// 1 to 999.
        #[schema(minimum = 1, maximum = 999)]
        times: u16,
    },
}

impl From<WeekdayName> for Weekday {
    fn from(name: WeekdayName) -> Self {
        match name {
            WeekdayName::Monday => Self::Monday,
            WeekdayName::Tuesday => Self::Tuesday,
            WeekdayName::Wednesday => Self::Wednesday,
            WeekdayName::Thursday => Self::Thursday,
            WeekdayName::Friday => Self::Friday,
            WeekdayName::Saturday => Self::Saturday,
            WeekdayName::Sunday => Self::Sunday,
        }
    }
}

impl From<Weekday> for WeekdayName {
    fn from(weekday: Weekday) -> Self {
        match weekday {
            Weekday::Monday => Self::Monday,
            Weekday::Tuesday => Self::Tuesday,
            Weekday::Wednesday => Self::Wednesday,
            Weekday::Thursday => Self::Thursday,
            Weekday::Friday => Self::Friday,
            Weekday::Saturday => Self::Saturday,
            Weekday::Sunday => Self::Sunday,
        }
    }
}

/// The date in `text`, or the refusal of `field`.
pub(super) fn day_of(text: &str, field: &str) -> Result<CalendarDate, Failure> {
    text.parse()
        .map_err(|_| ErrorCode::InvalidRequest.naming(field))
}

fn interval(every: u16) -> Result<Interval, Failure> {
    Interval::new(every).map_err(|_| ErrorCode::InvalidRequest.naming("rule.every"))
}

impl RuleBody {
    pub(super) fn rule(&self) -> Result<Rule, Failure> {
        match *self {
            Self::Week { every, weekday } => weekly(every, weekday),
            Self::Month { every, day } => monthly(every, day),
        }
    }
}

fn weekly(every: u16, weekday: WeekdayName) -> Result<Rule, Failure> {
    Ok(Rule::new(
        interval(every)?,
        FallsOn::Weekday(weekday.into()),
    ))
}

fn monthly(every: u16, day: u8) -> Result<Rule, Failure> {
    let day = DayOfMonth::new(day);
    let day = day.map_err(|_| ErrorCode::InvalidRequest.naming("rule.day"))?;
    Ok(Rule::new(interval(every)?, FallsOn::Day(day)))
}

impl From<Rule> for RuleBody {
    fn from(rule: Rule) -> Self {
        let every = rule.every().get();
        match rule.falls_on() {
            FallsOn::Weekday(weekday) => Self::Week {
                every,
                weekday: weekday.into(),
            },
            FallsOn::Day(day) => Self::Month {
                every,
                day: day.get(),
            },
        }
    }
}

fn times(count: u16) -> Result<Limit, Failure> {
    let times = Times::new(count);
    let times = times.map_err(|_| ErrorCode::InvalidRequest.naming("limit.times"))?;
    Ok(Limit::Times(times))
}

/// The limit sent, never when none is.
pub(super) fn limit_of(sent: Option<&LimitBody>) -> Result<Limit, Failure> {
    match sent {
        None => Ok(Limit::Never),
        Some(LimitBody::Until { until }) => day_of(until, "limit.until").map(Limit::Until),
        Some(LimitBody::Times { times: count }) => times(*count),
    }
}

impl LimitBody {
    /// The body of `limit`, `None` when there is none.
    pub(super) fn sent(limit: Limit) -> Option<Self> {
        match limit {
            Limit::Never => None,
            Limit::Until(date) => Some(Self::Until {
                until: date.to_string(),
            }),
            Limit::Times(times) => Some(Self::Times { times: times.get() }),
        }
    }
}
