//! A recurrence as folded from its events, and what it accepts.

use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::Aggregate;

use super::schedule::{self, Dated};
use super::{Occurrence, Plan, RecurrenceEvent, RecurrenceId, Span, Version};

mod anchor;
mod breaks;
mod error;
mod request;

use anchor::{PERIOD, anchored, kept_before, later};
use breaks::Breaks;
pub use error::RecurrenceError;
pub use request::{Declaration, EditRequest, Rhythm};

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

/// A recurrence: every version of its plan and when it stood still.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recurrence {
    versions: Versions,
    declared_on: CalendarDate,
    breaks: Breaks,
}

impl Recurrence {
    fn declared(version: Version, declared_on: CalendarDate) -> Self {
        Self {
            versions: Versions(vec![version]),
            declared_on,
            breaks: Breaks::default(),
        }
    }

    /// The first day it may give a date.
    #[must_use]
    pub fn start(&self) -> CalendarDate {
        let first = self.versions.0.first();
        first.map_or(self.declared_on, |version| version.span().from())
    }

    /// The person's day when it was declared.
    #[must_use]
    pub const fn declared_day(&self) -> CalendarDate {
        self.declared_on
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

    /// The event that pauses it from `today` on.
    ///
    /// # Errors
    ///
    /// [`RecurrenceError::Ended`] or [`RecurrenceError::AlreadyPaused`].
    pub fn pause(&self, today: CalendarDate) -> Result<RecurrenceEvent, RecurrenceError> {
        self.open()?;
        let free = !self.breaks.is_paused();
        free.then_some(RecurrenceEvent::Paused(today))
            .ok_or(RecurrenceError::AlreadyPaused)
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

    /// The event that ends it from `today` on, paused or not.
    ///
    /// # Errors
    ///
    /// [`RecurrenceError::Ended`].
    pub fn end(&self, today: CalendarDate) -> Result<RecurrenceEvent, RecurrenceError> {
        self.open()?;
        Ok(RecurrenceEvent::Ended(today))
    }

    fn changed(mut self, event: &RecurrenceEvent) -> Result<Self, RecurrenceError> {
        match event {
            RecurrenceEvent::Declared { .. } => return Err(RecurrenceError::DeclaredTwice),
            RecurrenceEvent::Edited(version) => self.replace(version),
            RecurrenceEvent::Paused(day) => self.breaks.pause(*day),
            RecurrenceEvent::Resumed(day) => self.breaks.resume(*day),
            RecurrenceEvent::Ended(day) => self.breaks.end(*day),
        }
        Ok(self)
    }

    fn replace(&mut self, version: &Version) {
        let kept = kept_before(&self.versions.0, version.span().from()).len();
        self.versions.0.truncate(kept);
        self.versions.0.push(version.clone());
    }

    /// The recurrence a history starts with.
    fn first(event: &RecurrenceEvent) -> Result<Self, RecurrenceError> {
        match event {
            RecurrenceEvent::Declared { version, day } => Ok(Self::declared(version.clone(), *day)),
            _ => Err(RecurrenceError::Undeclared),
        }
    }
}

/// `given` with the date found, unless its limit is reached.
fn counted(mut given: Vec<Occurrence>, found: Dated) -> Vec<Occurrence> {
    let date = found.occurrence().date();
    let allowed = found.limit().allows(date, given.len());
    given.extend(allowed.then_some(found.occurrence()));
    given
}

impl Aggregate for Recurrence {
    type Identity = RecurrenceId;
    type Event = RecurrenceEvent;
    type Error = RecurrenceError;

    const STREAM_TYPE: &str = "recurrences.recurrence";

    fn apply(state: Option<Self>, event: &Self::Event) -> Result<Self, Self::Error> {
        match (state, event) {
            (None, event) => Self::first(event),
            (Some(recurrence), event) => recurrence.changed(event),
        }
    }
}
