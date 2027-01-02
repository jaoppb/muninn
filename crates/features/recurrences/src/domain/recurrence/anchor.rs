//! Which week or month an edited rule counts its interval from.

use muninn_core::calendar::CalendarDate;

use super::{EditRequest, RecurrenceError, Rhythm};
use crate::domain::schedule::Dated;
use crate::domain::{Boundary, Occurrence, Period, Version, schedule};

/// Enough days to hold the week or month of a day.
pub(super) const PERIOD: i32 = 62;

/// `date` moved `days` on, or the last day of the calendar.
pub(super) fn later(date: CalendarDate, days: i32) -> CalendarDate {
    let end = || CalendarDate::new(9999, 12, 31).unwrap_or(date);
    date.add_days(days).unwrap_or_else(end)
}

/// A day of the week or month `request` counts its interval from, after the versions `kept`.
pub(super) fn anchored(
    kept: &[Version],
    request: &EditRequest,
) -> Result<CalendarDate, RecurrenceError> {
    let previous = kept.last().ok_or(RecurrenceError::Undeclared)?;
    let (old, new) = (previous.plan().rule(), request.plan().rule());
    let same = old.unit() == new.unit() && old.every() == new.every();
    let default = if same { Rhythm::Keep } else { Rhythm::Restart };
    match request.rhythm().unwrap_or(default) {
        Rhythm::Keep if old.unit() == new.unit() => Ok(previous.span().anchor()),
        Rhythm::Keep => Err(RecurrenceError::NoRhythmToKeep),
        Rhythm::Restart => restarted(kept, request),
    }
}

/// A day of the first week or month the new rule fills on its own: that of the chosen day when
/// the edit gives it a date, the following one when the old date stays before the chosen day,
/// or else that of the first date on or after that day.
fn restarted(kept: &[Version], request: &EditRequest) -> Result<CalendarDate, RecurrenceError> {
    let (rule, from) = (request.plan().rule(), request.from());
    let period = Period::containing(rule.unit(), from);
    let dates = schedule::dates(kept, later(from, PERIOD));
    let mut dates = dates.into_iter().map(Dated::occurrence);
    let old = dates
        .find(|found| found.period() == period)
        .map(Occurrence::date);
    let contested = old.and_then(|old| contested(period, old, request));
    contested
        .or_else(|| rule.first_from(from))
        .ok_or(RecurrenceError::NoDate)
}

/// Where counting starts when the old date of `period` and the new one are on opposite sides of
/// the chosen day.
fn contested(period: Period, old: CalendarDate, request: &EditRequest) -> Option<CalendarDate> {
    let rule = request.plan().rule();
    let new = rule.date_in(period)?;
    if (old < request.from()) == (new < request.from()) {
        return None;
    }
    let taken = request.boundary() == Boundary::NewDate || old >= request.from();
    if taken {
        Some(new)
    } else {
        rule.date_in(period.next()?)
    }
}

/// The versions an edit from `from` leaves: those that applied from an earlier day, and always
/// the declaration.
pub(super) fn kept_before(versions: &[Version], from: CalendarDate) -> &[Version] {
    let later = versions.iter().skip(1);
    let earlier = later.take_while(|version| version.span().from() < from);
    let kept = earlier.count().saturating_add(1);
    versions.get(..kept).unwrap_or(versions)
}
