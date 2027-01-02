//! A version of a recurrence as stored.

use muninn_core::calendar::{CalendarDate, Weekday};
use muninn_core::event_store::Cause;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::known;
use super::terms::TermsV1;
use crate::domain::{
    Boundary, DayOfMonth, FallsOn, Interval, Limit, Plan, Rule, Span, Times, Version,
};

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum WeekdayV1 {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

impl From<Weekday> for WeekdayV1 {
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

impl From<WeekdayV1> for Weekday {
    fn from(weekday: WeekdayV1) -> Self {
        match weekday {
            WeekdayV1::Monday => Self::Monday,
            WeekdayV1::Tuesday => Self::Tuesday,
            WeekdayV1::Wednesday => Self::Wednesday,
            WeekdayV1::Thursday => Self::Thursday,
            WeekdayV1::Friday => Self::Friday,
            WeekdayV1::Saturday => Self::Saturday,
            WeekdayV1::Sunday => Self::Sunday,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "unit", rename_all = "snake_case", deny_unknown_fields)]
enum RuleV1 {
    Week { every: u16, weekday: WeekdayV1 },
    Month { every: u16, day: u8 },
}

impl From<Rule> for RuleV1 {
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

impl TryFrom<RuleV1> for Rule {
    type Error = Cause;

    fn try_from(record: RuleV1) -> Result<Self, Cause> {
        let (every, falls_on) = match record {
            RuleV1::Week { every, weekday } => (every, FallsOn::Weekday(weekday.into())),
            RuleV1::Month { every, day } => (every, FallsOn::Day(DayOfMonth::new(day)?)),
        };
        Ok(Self::new(Interval::new(every)?, falls_on))
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum BoundaryV1 {
    OldDate,
    NewDate,
}

/// Where a version applies.
#[derive(Serialize, Deserialize)]
struct SpanV1 {
    from: String,
    anchor: String,
    boundary: BoundaryV1,
}

/// The rule of a version, when it stops and what it registers.
#[derive(Serialize, Deserialize)]
struct PlanV1 {
    rule: RuleV1,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    until: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    times: Option<u16>,
    terms: TermsV1,
}

/// A version of a recurrence.
#[derive(Serialize, Deserialize)]
pub(super) struct VersionV1 {
    #[serde(flatten)]
    span: SpanV1,
    #[serde(flatten)]
    plan: PlanV1,
    #[serde(flatten)]
    unknown: Map<String, Value>,
}

impl From<Span> for SpanV1 {
    fn from(span: Span) -> Self {
        Self {
            from: span.from().to_string(),
            anchor: span.anchor().to_string(),
            boundary: match span.boundary() {
                Boundary::OldDate => BoundaryV1::OldDate,
                Boundary::NewDate => BoundaryV1::NewDate,
            },
        }
    }
}

impl From<&Plan> for PlanV1 {
    fn from(plan: &Plan) -> Self {
        let (until, times) = match plan.limit() {
            Limit::Never => (None, None),
            Limit::Until(last) => (Some(last.to_string()), None),
            Limit::Times(times) => (None, Some(times.get())),
        };
        Self {
            rule: plan.rule().into(),
            until,
            times,
            terms: plan.terms().into(),
        }
    }
}

impl From<&Version> for VersionV1 {
    fn from(version: &Version) -> Self {
        Self {
            span: version.span().into(),
            plan: version.plan().into(),
            unknown: Map::new(),
        }
    }
}

fn limit(until: Option<String>, times: Option<u16>) -> Result<Limit, Cause> {
    match (until, times) {
        (None, None) => Ok(Limit::Never),
        (Some(last), None) => Ok(Limit::Until(last.parse::<CalendarDate>()?)),
        (None, Some(times)) => Ok(Limit::Times(Times::new(times)?)),
        (Some(_), Some(_)) => Err("the event holds two limits".into()),
    }
}

impl TryFrom<SpanV1> for Span {
    type Error = Cause;

    fn try_from(record: SpanV1) -> Result<Self, Cause> {
        let boundary = match record.boundary {
            BoundaryV1::OldDate => Boundary::OldDate,
            BoundaryV1::NewDate => Boundary::NewDate,
        };
        let (from, anchor) = (record.from.parse()?, record.anchor.parse()?);
        Ok(Self::new(from, anchor, boundary))
    }
}

impl TryFrom<PlanV1> for Plan {
    type Error = Cause;

    fn try_from(record: PlanV1) -> Result<Self, Cause> {
        let stops = limit(record.until, record.times)?;
        let terms = record.terms.try_into()?;
        Ok(Self::new(record.rule.try_into()?, terms, stops))
    }
}

impl TryFrom<VersionV1> for Version {
    type Error = Cause;

    fn try_from(record: VersionV1) -> Result<Self, Cause> {
        known(&record.unknown)?;
        Ok(Self::new(record.span.try_into()?, record.plan.try_into()?))
    }
}
