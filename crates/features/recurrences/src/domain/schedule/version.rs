//! What a person declared, and from which day it applies.

use muninn_core::calendar::CalendarDate;

use super::super::Terms;
use super::{Period, Rule};

/// A number of times outside 1 to 999 is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Times(u16);

impl Times {
    /// The largest one.
    pub const MOST: u16 = 999;

    /// `count` times.
    ///
    /// # Errors
    ///
    /// [`super::InvalidRule`].
    pub fn new(count: u16) -> Result<Self, super::InvalidRule> {
        let allowed = (1..=Self::MOST).contains(&count);
        allowed.then_some(Self(count)).ok_or(super::InvalidRule)
    }

    /// The number.
    #[must_use]
    pub const fn get(self) -> u16 {
        self.0
    }
}

/// When a recurrence stops giving dates by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Limit {
    /// Never.
    #[default]
    Never,
    /// After this day, which it may still fall on.
    Until(CalendarDate),
    /// Once it has given this many dates, counted from its start.
    Times(Times),
}

impl Limit {
    /// Whether a date on `date` is still given after `given` others.
    #[must_use]
    pub fn allows(self, date: CalendarDate, given: usize) -> bool {
        match self {
            Self::Never => true,
            Self::Until(last) => date <= last,
            Self::Times(times) => given < usize::from(times.get()),
        }
    }
}

/// What a person declares: the rule, what each date registers and when it stops.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    rule: Rule,
    terms: Terms,
    limit: Limit,
}

impl Plan {
    /// `terms` on the dates of `rule`, until `limit`.
    #[must_use]
    pub const fn new(rule: Rule, terms: Terms, limit: Limit) -> Self {
        Self { rule, terms, limit }
    }

    /// The rule.
    #[must_use]
    pub const fn rule(&self) -> Rule {
        self.rule
    }

    /// What each date registers.
    #[must_use]
    pub const fn terms(&self) -> &Terms {
        &self.terms
    }

    /// When it stops.
    #[must_use]
    pub const fn limit(&self) -> Limit {
        self.limit
    }
}

/// Which date a week or month keeps when the old and the new one are on opposite sides of the
/// day an edit applies from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Boundary {
    /// The date it had.
    #[default]
    OldDate,
    /// The date of the new rule, even when it is before the chosen day.
    NewDate,
}

/// Where a version applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    from: CalendarDate,
    anchor: CalendarDate,
    boundary: Boundary,
}

impl Span {
    /// From `from` on, counting every N from the week or month of `anchor`.
    #[must_use]
    pub const fn new(from: CalendarDate, anchor: CalendarDate, boundary: Boundary) -> Self {
        Self {
            from,
            anchor,
            boundary,
        }
    }

    /// The first day it applies to.
    #[must_use]
    pub const fn from(self) -> CalendarDate {
        self.from
    }

    /// A day of the week or month the interval counts from.
    #[must_use]
    pub const fn anchor(self) -> CalendarDate {
        self.anchor
    }

    /// Which date a contested week or month keeps.
    #[must_use]
    pub const fn boundary(self) -> Boundary {
        self.boundary
    }
}

/// A plan and where it applies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    span: Span,
    plan: Plan,
}

impl Version {
    /// `plan` over `span`.
    #[must_use]
    pub const fn new(span: Span, plan: Plan) -> Self {
        Self { span, plan }
    }

    /// Where it applies.
    #[must_use]
    pub const fn span(&self) -> Span {
        self.span
    }

    /// What it declares.
    #[must_use]
    pub const fn plan(&self) -> &Plan {
        &self.plan
    }

    /// The week or month of its own unit that `date` is in.
    #[must_use]
    pub fn period_of(&self, date: CalendarDate) -> Period {
        Period::containing(self.plan.rule.unit(), date)
    }
}
