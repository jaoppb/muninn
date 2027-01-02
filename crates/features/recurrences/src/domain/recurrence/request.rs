//! What declaring and editing a recurrence ask for.

use muninn_core::calendar::CalendarDate;

use super::RecurrenceError;
use crate::domain::{Boundary, Overdue, Plan, Reach, RecurrenceEvent, Span};

/// Whether an edit counts its interval from where the rule before it did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rhythm {
    /// The same weeks or months as before.
    Keep,
    /// Counted again from the chosen day.
    Restart,
}

/// A new recurrence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declaration {
    plan: Plan,
    start: CalendarDate,
    reach: Reach,
}

impl Declaration {
    /// `plan` from `start` on.
    #[must_use]
    pub const fn new(plan: Plan, start: CalendarDate) -> Self {
        Self {
            plan,
            start,
            reach: Reach::FromToday,
        }
    }

    /// The same with the dates `reach` says are occurrences.
    #[must_use]
    pub const fn reaching(mut self, reach: Reach) -> Self {
        self.reach = reach;
        self
    }

    /// What is declared.
    #[must_use]
    pub const fn plan(&self) -> &Plan {
        &self.plan
    }

    /// The event of declaring it on the person's day `today`. The first date is the first one
    /// the rule gives on or after the start.
    ///
    /// # Errors
    ///
    /// [`RecurrenceError::NoDate`].
    pub fn declared_on(self, today: CalendarDate) -> Result<RecurrenceEvent, RecurrenceError> {
        let anchor = self.plan.rule().first_from(self.start);
        let anchor = anchor.ok_or(RecurrenceError::NoDate)?;
        let span = Span::new(self.start, anchor, Boundary::OldDate);
        let declared = RecurrenceEvent::declared(span, self.plan, today);
        Ok(declared.reaching(self.reach))
    }
}

/// New values and a new rule from a chosen day on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditRequest {
    plan: Plan,
    from: CalendarDate,
    rhythm: Option<Rhythm>,
    boundary: Boundary,
}

impl EditRequest {
    /// `plan` from `from` on, keeping the rhythm when `N` stays the same, and the old date of a
    /// contested week or month.
    #[must_use]
    pub fn new(plan: Plan, from: CalendarDate) -> Self {
        Self {
            plan,
            from,
            rhythm: None,
            boundary: Boundary::default(),
        }
    }

    /// The same with the rhythm chosen, `None` for the default.
    #[must_use]
    pub const fn counting(mut self, rhythm: Option<Rhythm>) -> Self {
        self.rhythm = rhythm;
        self
    }

    /// The same keeping the date `boundary` says.
    #[must_use]
    pub const fn keeping(mut self, boundary: Boundary) -> Self {
        self.boundary = boundary;
        self
    }

    /// What it declares.
    #[must_use]
    pub const fn plan(&self) -> &Plan {
        &self.plan
    }

    pub(super) const fn from(&self) -> CalendarDate {
        self.from
    }

    pub(super) const fn rhythm(&self) -> Option<Rhythm> {
        self.rhythm
    }

    pub(super) const fn boundary(&self) -> Boundary {
        self.boundary
    }

    pub(super) fn into_plan(self) -> Plan {
        self.plan
    }
}

/// Pausing or ending a recurrence on a person's day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stop {
    today: CalendarDate,
    overdue: Option<Overdue>,
}

impl Stop {
    /// On `today`, saying nothing about overdue occurrences.
    #[must_use]
    pub const fn from_day(today: CalendarDate) -> Self {
        Self {
            today,
            overdue: None,
        }
    }

    /// The same with what happens to the overdue occurrences.
    #[must_use]
    pub const fn with(mut self, overdue: Option<Overdue>) -> Self {
        self.overdue = overdue;
        self
    }

    pub(super) const fn today(self) -> CalendarDate {
        self.today
    }

    pub(super) const fn overdue(self) -> Option<Overdue> {
        self.overdue
    }
}
