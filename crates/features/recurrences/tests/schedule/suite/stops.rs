//! What pausing and ending do to the overdue occurrences.

use muninn_core::Uuid;
use muninn_core::occurrence::State;
use muninn_recurrences::domain::{
    Adjustment, EntryId, Overdue, Reach, RecurrenceError, RecurrenceStatus, Stop,
};

use super::support::{after, day, keeping, late, listed, period, stopped};

#[test]
fn pausing_or_ending_with_an_overdue_occurrence_needs_the_choice() {
    let rent = late(Reach::FromStart);
    let silent = Stop::from_day(day("2027-03-01"));

    let paused = rent.pause(silent).err();
    let ended = rent.end(silent).err();

    assert_eq!(paused, Some(RecurrenceError::OverdueChoiceRequired));
    assert_eq!(ended, Some(RecurrenceError::OverdueChoiceRequired));
}

#[test]
fn a_stop_with_nothing_overdue_needs_no_choice() {
    let rent = late(Reach::FromToday);

    let paused = rent.pause(Stop::from_day(day("2027-03-01"))).unwrap();
    let ended = rent.end(Stop::from_day(day("2027-03-10"))).unwrap();

    assert_eq!(paused.iter().count(), 1);
    assert_eq!(ended.iter().count(), 1);
}

#[test]
fn a_stop_that_skips_writes_the_skip_and_the_stop_together() {
    let rent = late(Reach::FromStart);
    let skipping = Stop::from_day(day("2027-03-01")).with(Some(Overdue::Skip));

    let events = rent.end(skipping);
    assert_eq!(events.as_ref().map(|events| events.iter().count()), Ok(2));
    let ended = stopped(rent, events);

    assert_eq!(ended.status(), RecurrenceStatus::Ended);
    assert_eq!(ended.overdue(day("2027-03-01")).len(), 0);
    assert_eq!(
        listed(&ended, "2027-01-01", "2027-12-31"),
        ["2027-01-10", "2027-02-10"]
    );
    let january = ended.occurrence(period("2027-01")).unwrap();
    assert_eq!(*january.standing().state(), State::Skipped);
}

#[test]
fn occurrences_kept_by_an_ended_recurrence_still_take_every_change() {
    let rent = late(Reach::FromStart);
    let events = rent.end(keeping("2027-03-01"));
    let ended = stopped(rent, events);
    assert_eq!(ended.overdue(day("2027-03-01")).len(), 2);

    let entry = EntryId::from(Uuid::now_v7());
    let confirmed = ended.confirm(period("2027-01"), entry).unwrap().unwrap();
    let ended = after(ended, Ok(confirmed));
    let moved = Adjustment::new(None, Some(day("2027-03-20"))).unwrap();
    let event = ended.adjust(period("2027-02"), moved);
    let ended = after(ended, event);
    let event = ended.skip(period("2027-02"));
    let ended = after(ended, event);

    assert_eq!(ended.overdue(day("2027-04-01")).len(), 0);
    assert_eq!(ended.confirmed_by(entry), Some(period("2027-01")));
}

#[test]
fn occurrences_kept_by_a_paused_recurrence_still_take_every_change() {
    let rent = late(Reach::FromStart);
    let events = rent.pause(keeping("2027-03-01"));
    let paused = stopped(rent, events);

    let event = paused.skip(period("2027-01"));
    let paused = after(paused, event);
    let entry = EntryId::from(Uuid::now_v7());
    let confirmed = paused.confirm(period("2027-02"), entry).unwrap().unwrap();
    let paused = after(paused, Ok(confirmed));

    assert_eq!(paused.status(), RecurrenceStatus::Paused);
    assert_eq!(paused.overdue(day("2027-04-01")).len(), 0);
    assert_eq!(
        listed(&paused, "2027-01-01", "2027-12-31"),
        ["2027-01-10", "2027-02-10"]
    );
}
