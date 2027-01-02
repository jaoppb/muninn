//! When a recurrence stood still: its pauses and its end.

use muninn_core::calendar::CalendarDate;

/// A pause, from the day it started until the day it was resumed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pause {
    from: CalendarDate,
    until: Option<CalendarDate>,
}

impl Pause {
    /// Whether `date` falls in it. The day of resuming does not.
    fn holds(self, date: CalendarDate) -> bool {
        date >= self.from && self.until.is_none_or(|until| date < until)
    }
}

/// The pauses of a recurrence, oldest first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Pauses(Vec<Pause>);

/// The pauses and the end of a recurrence.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Breaks {
    pauses: Pauses,
    ended: Option<CalendarDate>,
}

impl Breaks {
    pub(super) const fn ended(&self) -> Option<CalendarDate> {
        self.ended
    }

    pub(super) fn is_paused(&self) -> bool {
        self.pauses
            .0
            .last()
            .is_some_and(|pause| pause.until.is_none())
    }

    pub(super) fn pause(&mut self, day: CalendarDate) {
        self.pauses.0.push(Pause {
            from: day,
            until: None,
        });
    }

    pub(super) fn resume(&mut self, day: CalendarDate) {
        let last = self.pauses.0.last_mut().into_iter();
        last.for_each(|pause| pause.until = Some(day));
    }

    pub(super) const fn end(&mut self, day: CalendarDate) {
        self.ended = Some(day);
    }

    /// Whether it gives a date on `date`.
    pub(super) fn runs_on(&self, date: CalendarDate) -> bool {
        let over = self.ended.is_some_and(|end| date >= end);
        !over && !self.pauses.0.iter().any(|pause| pause.holds(date))
    }
}
