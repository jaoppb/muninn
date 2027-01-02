//! Rules, plans and recurrences to test with.

use muninn_core::calendar::{CalendarDate, Weekday};
use muninn_core::event_store::{Aggregate, NonEmpty};
use muninn_core::money::{Currency, Money};
use muninn_recurrences::domain::{
    AccountId, Amount, DayOfMonth, Declaration, EditRequest, FallsOn, Interval, Limit, Method,
    Overdue, Payment, Period, Plan, Reach, Recurrence, RecurrenceError, RecurrenceEvent, Rule,
    SourceId, Stop, Terms,
};

#[cfg(test)]
pub(super) fn day(text: &str) -> CalendarDate {
    text.parse().unwrap()
}

#[cfg(test)]
pub(super) fn monthly(every: u16, number: u8) -> Rule {
    let falls_on = FallsOn::Day(DayOfMonth::new(number).unwrap());
    Rule::new(Interval::new(every).unwrap(), falls_on)
}

#[cfg(test)]
pub(super) fn weekly(every: u16, weekday: Weekday) -> Rule {
    Rule::new(Interval::new(every).unwrap(), FallsOn::Weekday(weekday))
}

#[cfg(test)]
pub(super) fn plan(rule: Rule, limit: Limit) -> Plan {
    let value = Amount::new(Money::new(1000, Currency::BRL)).unwrap();
    let payment = Payment::Received {
        source: SourceId::from(muninn_core::Uuid::now_v7()),
        into: AccountId::from(muninn_core::Uuid::now_v7()),
        method: Some(Method::Pix),
    };
    Plan::new(rule, Terms::new(value, payment), limit)
}

#[cfg(test)]
pub(super) fn declared(rule: Rule, limit: Limit, start: &str) -> Recurrence {
    let declaration = Declaration::new(plan(rule, limit), day(start));
    let event = declaration.declared_on(day("2027-01-01")).unwrap();
    Recurrence::apply(None, &event).unwrap()
}

#[cfg(test)]
pub(super) fn after(
    recurrence: Recurrence,
    event: Result<RecurrenceEvent, RecurrenceError>,
) -> Recurrence {
    Recurrence::apply(Some(recurrence), &event.unwrap()).unwrap()
}

/// The recurrence after every event of a pause or an end.
#[cfg(test)]
pub(super) fn stopped(
    recurrence: Recurrence,
    events: Result<NonEmpty<RecurrenceEvent>, RecurrenceError>,
) -> Recurrence {
    let events = events.unwrap();
    let folded = events.iter().try_fold(Some(recurrence), |state, event| {
        Recurrence::apply(state, event).map(Some)
    });
    folded.unwrap().unwrap()
}

/// A stop on `today` that keeps what is overdue.
#[cfg(test)]
pub(super) fn keeping(today: &str) -> Stop {
    Stop::from_day(day(today)).with(Some(Overdue::Keep))
}

/// Monthly on the 10th since January, declared on the first of March.
#[cfg(test)]
pub(super) fn late(reach: Reach) -> Recurrence {
    let declaration = Declaration::new(plan(monthly(1, 10), Limit::Never), day("2027-01-01"));
    let event = declaration.reaching(reach).declared_on(day("2027-03-01"));
    Recurrence::apply(None, &event.unwrap()).unwrap()
}

#[cfg(test)]
pub(super) fn period(text: &str) -> Period {
    text.parse().unwrap()
}

/// The dates of the occurrences from `first` to `last`.
#[cfg(test)]
pub(super) fn listed(recurrence: &Recurrence, first: &str, last: &str) -> Vec<String> {
    let found = recurrence.occurrences(day(first), day(last));
    found.iter().map(|found| found.date().to_string()).collect()
}

#[cfg(test)]
pub(super) fn dates(recurrence: &Recurrence, first: &str, last: &str) -> Vec<String> {
    let found = recurrence.dates(day(first), day(last));
    found.iter().map(|found| found.date().to_string()).collect()
}

#[cfg(test)]
pub(super) fn edited(recurrence: Recurrence, rule: Rule, from: &str) -> Recurrence {
    let request = EditRequest::new(plan(rule, Limit::Never), day(from));
    let event = recurrence.edit(request);
    after(recurrence, event)
}

#[cfg(test)]
pub(super) fn edited_with(recurrence: Recurrence, request: EditRequest) -> Recurrence {
    let event = recurrence.edit(request);
    after(recurrence, event)
}
