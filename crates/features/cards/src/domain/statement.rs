//! Which statement a purchase is on. A statement is identified by its closing date, covers the
//! closing date before it up to the day before its own, and is called by a month.

use muninn_core::calendar::{CalendarDate, Month};

use super::{Cycle, DayOfMonth, next_business_day};

/// The closing and due days a card has from a day on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CycleChange {
    set_on: CalendarDate,
    cycle: Cycle,
}

impl CycleChange {
    /// `cycle`, set on `set_on`.
    #[must_use]
    pub const fn new(set_on: CalendarDate, cycle: Cycle) -> Self {
        Self { set_on, cycle }
    }

    /// The day it was set.
    #[must_use]
    pub const fn set_on(self) -> CalendarDate {
        self.set_on
    }

    /// The days.
    #[must_use]
    pub const fn cycle(self) -> Cycle {
        self.cycle
    }
}

/// Every closing and due day a card had, oldest first.
///
/// The first also applies to all the time before it. A later one applies to the closing dates
/// after the day it was set, so that a statement already closed keeps its date.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CycleHistory(Vec<CycleChange>);

impl CycleHistory {
    /// The history of `changes`, oldest first.
    #[must_use]
    pub const fn new(changes: Vec<CycleChange>) -> Self {
        Self(changes)
    }

    /// The closing date of the statement a purchase on `date` is on: the first one after it.
    /// `None` without a history or past the calendar.
    #[must_use]
    pub fn closing_after(&self, date: CalendarDate) -> Option<CalendarDate> {
        let ends = self.0.iter().skip(1).map(|change| Some(change.set_on));
        let segments = self.0.iter().zip(ends.chain([None])).enumerate();
        let mut segments = segments.map(|(index, (change, end))| Segment {
            since: (index > 0).then_some(change.set_on),
            closing: change.cycle.closing(),
            until: end,
        });
        segments.find_map(|segment| segment.closing_after(date))
    }

    /// The first day of the statement closing on `closing`: the closing date before it.
    #[must_use]
    pub fn opening_of(&self, closing: CalendarDate) -> Option<CalendarDate> {
        let before = |date: &CalendarDate| date.add_days(-1);
        let days = std::iter::successors(before(&closing), before);
        let held = days.take_while(|day| self.closing_after(*day) == Some(closing));
        held.last()
    }

    /// The closing dates of the statement of `date` and of every one after it.
    pub fn closings_after(&self, date: CalendarDate) -> impl Iterator<Item = CalendarDate> {
        let next = |closing: &CalendarDate| self.closing_after(*closing);
        std::iter::successors(self.closing_after(date), next)
    }

    /// Whether some statement of the card closes on `date`.
    #[must_use]
    pub fn closes_on(&self, date: CalendarDate) -> bool {
        let before = date.add_days(-1);
        before.and_then(|before| self.closing_after(before)) == Some(date)
    }

    /// When the statement closing on `closing` is due: the first due day after it, on a day
    /// banks settle on. A change of the days leaves the statements closed before it.
    #[must_use]
    pub fn due_after(&self, closing: CalendarDate) -> Option<CalendarDate> {
        let cycle = self.applied_to(closing)?;
        next_closing(cycle.due(), closing).map(next_business_day)
    }

    /// The month the statement closing on `closing` is named by: that of its due day, before a
    /// weekend or a holiday moves it. With unchanged days each month names one statement; after a
    /// change a month may name two, or none.
    #[must_use]
    pub fn month_of(&self, closing: CalendarDate) -> Option<Month> {
        let cycle = self.applied_to(closing)?;
        let closed = Month::containing(closing);
        let within = cycle.due().get() > cycle.closing().get();
        within.then_some(closed).or_else(|| closed.following())
    }

    /// The days the statement closing on `closing` was made with.
    fn applied_to(&self, closing: CalendarDate) -> Option<Cycle> {
        let mut before = self.0.iter().rev();
        let applied = before.find(|change| change.set_on < closing);
        applied
            .or_else(|| self.0.first())
            .map(|change| change.cycle)
    }
}

/// The time one closing day applied: to closing dates after `since`, the first one to all
/// before it, and up to `until`.
#[derive(Debug, Clone, Copy)]
struct Segment {
    since: Option<CalendarDate>,
    closing: DayOfMonth,
    until: Option<CalendarDate>,
}

impl Segment {
    fn closing_after(self, date: CalendarDate) -> Option<CalendarDate> {
        let after = self.since.map_or(date, |since| date.max(since));
        let found = next_closing(self.closing, after)?;
        self.until
            .is_none_or(|until| found <= until)
            .then_some(found)
    }
}

/// The first day after `date` that is `day` of its month, or the last day of a month without it.
fn next_closing(day: DayOfMonth, date: CalendarDate) -> Option<CalendarDate> {
    let this = closing_of(day, date.year(), date.month())?;
    if this > date {
        return Some(this);
    }
    match date.month() {
        12 => closing_of(day, date.year().checked_add(1)?, 1),
        month => closing_of(day, date.year(), month.checked_add(1)?),
    }
}

fn closing_of(day: DayOfMonth, year: u16, month: u8) -> Option<CalendarDate> {
    let mut days = (1..=day.get()).rev();
    days.find_map(|day| CalendarDate::new(year, month, day).ok())
}

/// Whether a statement still takes changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatementState {
    /// It does.
    Open,
    /// Its closing date came: nothing that moves money changes on it.
    Closed,
}

fn state_on(closing: CalendarDate, today: CalendarDate) -> StatementState {
    if today >= closing {
        return StatementState::Closed;
    }
    StatementState::Open
}

/// The statement a purchase is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Statement {
    closing: CalendarDate,
    state: StatementState,
}

impl Statement {
    /// The statement closing on `closing`, as of `today`. It is closed from that day on.
    #[must_use]
    pub fn as_of(closing: CalendarDate, today: CalendarDate) -> Self {
        Self {
            closing,
            state: state_on(closing, today),
        }
    }

    /// Its closing date.
    #[must_use]
    pub const fn closing(self) -> CalendarDate {
        self.closing
    }

    /// Whether it is closed.
    #[must_use]
    pub const fn state(self) -> StatementState {
        self.state
    }
}
