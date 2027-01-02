//! A recurrence as folded from its events, and what it accepts.

use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::NonEmpty;

use super::schedule::{self, Dated};
use super::{Occurrence, Overdue, Plan, Reach, RecurrenceEvent, Span, Version};

mod anchor;
mod breaks;
mod error;
mod fold;
mod ledger;
mod occurrences;
mod request;

use anchor::{PERIOD, anchored, kept_before, later};
use breaks::Breaks;
pub use error::RecurrenceError;
use ledger::Ledger;
pub use request::{Declaration, EditRequest, Rhythm, Stop};

/// How far past a day the next date can be: the largest interval in months, and some.
const REACH: i32 = 99 * 31 + 62;

/// Where a recurrence stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecurrenceStatus {
    /// It gives dates.
    Active,
    /// It gives none until it is resumed.
    Paused,
    /// It gives none from its last day on, for good.
    Ended,
}

/// Every version of a plan, the declaration first.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Versions(Vec<Version>);

/// The day a recurrence was declared on, and whether the dates before it are occurrences.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Origin {
    day: CalendarDate,
    reach: Reach,
}

impl Origin {
    const fn new(day: CalendarDate, reach: Reach) -> Self {
        Self { day, reach }
    }

    const fn day(self) -> CalendarDate {
        self.day
    }

    const fn reach(self) -> Reach {
        self.reach
    }
}

/// A recurrence: every version of its plan, when it stood still and what happened to its
/// occurrences.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recurrence {
    versions: Versions,
    origin: Origin,
    breaks: Breaks,
    ledger: Ledger,
}

impl Recurrence {
    fn declared(version: Version, origin: Origin) -> Self {
        Self {
            versions: Versions(vec![version]),
            origin,
            breaks: Breaks::default(),
            ledger: Ledger::default(),
        }
    }

    /// The first day it may give a date.
    #[must_use]
    pub fn start(&self) -> CalendarDate {
        let first = self.versions.0.first();
        first.map_or_else(|| self.origin.day(), |version| version.span().from())
    }

    /// The person's day when it was declared.
    #[must_use]
    pub const fn declared_day(&self) -> CalendarDate {
        self.origin.day()
    }

    /// Whether the dates before that day are occurrences.
    #[must_use]
    pub const fn reach(&self) -> Reach {
        self.origin.reach()
    }

    /// The last thing declared about it, `None` only for a history without versions.
    #[must_use]
    pub fn latest(&self) -> Option<&Version> {
        self.versions.0.last()
    }

    /// Where it stands.
    #[must_use]
    pub fn status(&self) -> RecurrenceStatus {
        let ended = self.breaks.ended().map(|_| RecurrenceStatus::Ended);
        let paused = self.breaks.is_paused().then_some(RecurrenceStatus::Paused);
        ended.or(paused).unwrap_or(RecurrenceStatus::Active)
    }

    /// Its dates from `first` to `last`, both included, oldest first.
    #[must_use]
    pub fn dates(&self, first: CalendarDate, last: CalendarDate) -> Vec<Occurrence> {
        let within = |date: CalendarDate| (first..=last).contains(&date);
        let given = self.given(last).into_iter();
        given.filter(|found| within(found.date())).collect()
    }

    /// The first date on or after `today`, `None` when none is to come.
    #[must_use]
    pub fn next_date(&self, today: CalendarDate) -> Option<CalendarDate> {
        let latest = self.latest().map_or(today, |version| version.span().from());
        let horizon = later(today.max(latest), REACH);
        let mut dates = self.given(horizon).into_iter().map(Occurrence::date);
        dates.find(|date| *date >= today)
    }

    /// Every date up to `last`. A date lost to a pause or the end does not use up a count.
    fn given(&self, last: CalendarDate) -> Vec<Occurrence> {
        let dates = schedule::dates(&self.versions.0, later(last, PERIOD)).into_iter();
        let reached = dates.filter(|found| found.occurrence().date() <= last);
        let running = reached.filter(|found| self.breaks.runs_on(found.occurrence().date()));
        running.fold(Vec::new(), counted)
    }

    /// The event that replaces the plan from a day on. It overrides edits that applied from
    /// that day or a later one.
    ///
    /// # Errors
    ///
    /// [`RecurrenceError::Ended`], [`RecurrenceError::BeforeStart`],
    /// [`RecurrenceError::FlowChanged`], [`RecurrenceError::NoRhythmToKeep`] or
    /// [`RecurrenceError::NoDate`].
    pub fn edit(&self, request: EditRequest) -> Result<RecurrenceEvent, RecurrenceError> {
        self.open()?;
        let started = request.from() >= self.start();
        started.then_some(()).ok_or(RecurrenceError::BeforeStart)?;
        let kept = kept_before(&self.versions.0, request.from());
        let previous = kept.last().ok_or(RecurrenceError::Undeclared)?;
        let flow = |plan: &Plan| plan.terms().payment().flow();
        let same = flow(previous.plan()) == flow(request.plan());
        same.then_some(()).ok_or(RecurrenceError::FlowChanged)?;
        let anchor = anchored(kept, &request)?;
        let span = Span::new(request.from(), anchor, request.boundary());
        Ok(RecurrenceEvent::Edited(Version::new(
            span,
            request.into_plan(),
        )))
    }

    const fn open(&self) -> Result<(), RecurrenceError> {
        match self.breaks.ended() {
            Some(_) => Err(RecurrenceError::Ended),
            None => Ok(()),
        }
    }

    /// The events that pause it from the day of `stop` on: its overdue occurrences skipped,
    /// when `stop` says so, and the pause.
    ///
    /// # Errors
    ///
    /// [`RecurrenceError::Ended`], [`RecurrenceError::AlreadyPaused`] or
    /// [`RecurrenceError::OverdueChoiceRequired`].
    pub fn pause(&self, stop: Stop) -> Result<NonEmpty<RecurrenceEvent>, RecurrenceError> {
        self.open()?;
        let free = !self.breaks.is_paused();
        free.then_some(()).ok_or(RecurrenceError::AlreadyPaused)?;
        self.stopped(stop, RecurrenceEvent::Paused(stop.today()))
    }

    /// `last` after what `stop` says about the overdue occurrences.
    fn stopped(
        &self,
        stop: Stop,
        last: RecurrenceEvent,
    ) -> Result<NonEmpty<RecurrenceEvent>, RecurrenceError> {
        let skipped = self.skip_overdue(stop.today());
        Ok(match (skipped, stop.overdue()) {
            (None, _) | (Some(_), Some(Overdue::Keep)) => NonEmpty::new(last),
            (Some(skipped), Some(Overdue::Skip)) => both(skipped, last),
            (Some(_), None) => return Err(RecurrenceError::OverdueChoiceRequired),
        })
    }

    /// The event that resumes it from `today` on.
    ///
    /// # Errors
    ///
    /// [`RecurrenceError::Ended`] or [`RecurrenceError::NotPaused`].
    pub fn resume(&self, today: CalendarDate) -> Result<RecurrenceEvent, RecurrenceError> {
        self.open()?;
        let paused = self.breaks.is_paused();
        paused
            .then_some(RecurrenceEvent::Resumed(today))
            .ok_or(RecurrenceError::NotPaused)
    }

    /// The events that end it from the day of `stop` on, paused or not: its overdue
    /// occurrences skipped, when `stop` says so, and the end.
    ///
    /// # Errors
    ///
    /// [`RecurrenceError::Ended`] or [`RecurrenceError::OverdueChoiceRequired`].
    pub fn end(&self, stop: Stop) -> Result<NonEmpty<RecurrenceEvent>, RecurrenceError> {
        self.open()?;
        self.stopped(stop, RecurrenceEvent::Ended(stop.today()))
    }
}

/// `first`, then `last`.
fn both(first: RecurrenceEvent, last: RecurrenceEvent) -> NonEmpty<RecurrenceEvent> {
    let mut events = NonEmpty::new(first);
    events.extend([last]);
    events
}

/// `given` with the date found, unless its limit is reached.
fn counted(mut given: Vec<Occurrence>, found: Dated) -> Vec<Occurrence> {
    let date = found.occurrence().date();
    let allowed = found.limit().allows(date, given.len());
    given.extend(allowed.then_some(found.occurrence()));
    given
}
