//! Which occurrences a recurrence has, and what each one accepts.

use muninn_core::Uuid;
use muninn_core::money::{Currency, Money};
use muninn_core::occurrence::State;
use muninn_recurrences::domain::{
    Adjustment, Amount, EntryId, Occurrence, Reach, RecurrenceError, RecurrenceEvent,
};

use super::support::{after, day, edited, late, listed, monthly, period};

#[cfg(test)]
fn amount(minor_units: i64, currency: Currency) -> Amount {
    Amount::new(Money::new(minor_units, currency)).unwrap()
}

#[cfg(test)]
fn moved(date: &str) -> Adjustment {
    Adjustment::new(None, Some(day(date))).unwrap()
}

#[cfg(test)]
fn valued(minor_units: i64) -> Adjustment {
    Adjustment::new(Some(amount(minor_units, Currency::BRL)), None).unwrap()
}

#[cfg(test)]
fn entry() -> EntryId {
    EntryId::from(Uuid::now_v7())
}

#[test]
fn occurrences_before_the_day_of_declaring_exist_only_when_asked_from_the_start() {
    let today = late(Reach::FromToday);
    let start = late(Reach::FromStart);

    assert_eq!(
        listed(&today, "2027-01-01", "2027-04-30"),
        ["2027-03-10", "2027-04-10"]
    );
    assert_eq!(
        listed(&start, "2027-01-01", "2027-04-30"),
        ["2027-01-10", "2027-02-10", "2027-03-10", "2027-04-10"]
    );
    let none = today.occurrence(period("2027-01")).err();
    assert_eq!(none, Some(RecurrenceError::NoOccurrence));
    assert_eq!(today.overdue(day("2027-03-01")).len(), 0);
}

#[test]
fn a_pending_occurrence_is_overdue_once_its_date_is_past() {
    let rent = late(Reach::FromStart);

    let on_the_day = rent.overdue(day("2027-02-10"));
    let after_it = rent.overdue(day("2027-02-11"));

    assert_eq!(on_the_day.len(), 1);
    assert_eq!(after_it.len(), 2);
    assert_eq!(after_it[0].date(), day("2027-01-10"));
    assert_eq!(after_it[1].date(), day("2027-02-10"));
}

#[test]
fn an_adjusted_date_replaces_the_scheduled_one_and_the_occurrence_keeps_its_period() {
    let rent = late(Reach::FromStart);
    let event = rent.adjust(period("2027-02"), moved("2027-03-05"));
    let rent = after(rent, event);

    let found = rent.occurrence(period("2027-02")).unwrap();

    assert_eq!(found.scheduled(), day("2027-02-10"));
    assert_eq!(found.date(), day("2027-03-05"));
    assert!(!found.is_overdue(day("2027-03-05")));
    assert!(found.is_overdue(day("2027-03-06")));
    assert_eq!(
        listed(&rent, "2027-01-01", "2027-03-31"),
        ["2027-01-10", "2027-03-05", "2027-03-10"]
    );
}

#[test]
fn an_occurrence_adjusted_to_an_earlier_date_is_overdue_from_that_date() {
    let rent = late(Reach::FromStart);
    let event = rent.adjust(period("2027-03"), moved("2027-02-20"));
    let rent = after(rent, event);

    let found = rent.occurrence(period("2027-03")).unwrap();

    assert!(!found.is_overdue(day("2027-02-20")));
    assert!(found.is_overdue(day("2027-02-21")));
}

#[test]
fn an_adjustment_can_be_removed_and_removing_none_changes_nothing() {
    let rent = late(Reach::FromStart);
    assert_eq!(rent.unadjust(period("2027-02")), Ok(None));
    let event = rent.adjust(period("2027-02"), moved("2027-02-15"));
    let rent = after(rent, event);

    let removed = rent.unadjust(period("2027-02")).unwrap().unwrap();
    let rent = after(rent, Ok(removed));

    let found = rent.occurrence(period("2027-02")).unwrap();
    assert_eq!(found.date(), day("2027-02-10"));
    assert_eq!(found.adjustment(), None);
}

#[test]
fn an_adjustment_stays_over_a_later_edit_and_only_the_rest_follows_the_edit() {
    let rent = late(Reach::FromStart);
    let event = rent.adjust(period("2027-04"), valued(700));
    let rent = after(rent, event);
    let event = rent.adjust(period("2027-05"), moved("2027-05-03"));
    let rent = after(rent, event);

    let rent = edited(rent, monthly(1, 20), "2027-04-01");

    let april = rent.occurrence(period("2027-04")).unwrap();
    let may = rent.occurrence(period("2027-05")).unwrap();
    assert_eq!(april.date(), day("2027-04-20"));
    let registered = rent.registers(&april).unwrap();
    assert_eq!(registered.value(), amount(700, Currency::BRL));
    assert_eq!(may.date(), day("2027-05-03"));
    assert_eq!(may.scheduled(), day("2027-05-20"));
    let registered = rent.registers(&may).unwrap();
    assert_eq!(registered.value(), amount(1000, Currency::BRL));
}

#[test]
fn a_value_in_another_currency_is_refused() {
    let rent = late(Reach::FromStart);
    let dollars = Adjustment::new(Some(amount(700, "USD".parse().unwrap())), None).unwrap();

    let refused = rent.adjust(period("2027-02"), dollars);

    assert_eq!(refused, Err(RecurrenceError::AdjustedCurrency));
}

#[test]
fn a_confirmation_takes_the_adjusted_date_and_is_repeatable_with_the_same_entry() {
    let rent = late(Reach::FromStart);
    let event = rent.adjust(period("2027-02"), moved("2027-02-15"));
    let rent = after(rent, event);
    let first = entry();

    let confirmed = rent.confirm(period("2027-02"), first).unwrap().unwrap();
    let occurrence = Occurrence::new(period("2027-02"), day("2027-02-15"));
    let expected = RecurrenceEvent::OccurrenceConfirmed {
        occurrence,
        entry: first,
    };
    assert_eq!(confirmed, expected);
    let rent = after(rent, Ok(confirmed));

    assert_eq!(rent.confirmed_by(first), Some(period("2027-02")));
    assert_eq!(rent.confirm(period("2027-02"), first), Ok(None));
    let other = rent.confirm(period("2027-02"), entry());
    assert_eq!(other, Err(RecurrenceError::OccurrenceConfirmed));
    assert_eq!(rent.overdue(day("2027-03-01")).len(), 1);
}

#[test]
fn a_voided_entry_returns_the_occurrence_to_pending_knowing_it_had_one() {
    let rent = late(Reach::FromStart);
    let first = entry();
    let confirmed = rent.confirm(period("2027-02"), first).unwrap().unwrap();
    let rent = after(rent, Ok(confirmed));

    let stranger = rent.void_entry(period("2027-02"), entry());
    assert_eq!(stranger, Err(RecurrenceError::OccurrenceNotConfirmed));
    let event = rent.void_entry(period("2027-02"), first);
    let rent = after(rent, event);

    let found = rent.occurrence(period("2027-02")).unwrap();
    assert!(found.standing().is_pending());
    assert!(found.standing().had_entry());
    assert_eq!(rent.confirmed_by(first), None);
    assert!(found.is_overdue(day("2027-03-01")));
}

#[test]
fn a_confirmed_or_skipped_occurrence_keeps_its_date_and_stays_listed_after_an_edit() {
    let rent = late(Reach::FromStart);
    let event = rent.skip(period("2027-01"));
    let rent = after(rent, event);
    let confirmed = rent.confirm(period("2027-02"), entry()).unwrap().unwrap();
    let rent = after(rent, Ok(confirmed));

    let rent = edited(rent, monthly(1, 20), "2027-01-01");

    assert_eq!(
        listed(&rent, "2027-01-01", "2027-03-31"),
        ["2027-01-10", "2027-02-10", "2027-03-20"]
    );
    let january = rent.occurrence(period("2027-01")).unwrap();
    assert_eq!(*january.standing().state(), State::Skipped);
}

#[test]
fn skipping_every_overdue_occurrence_is_one_event_and_none_overdue_gives_none() {
    let rent = late(Reach::FromStart);
    assert_eq!(rent.skip_overdue(day("2027-01-10")), None);

    let skipped = rent.skip_overdue(day("2027-03-01")).unwrap();
    let rent = after(rent, Ok(skipped));

    assert_eq!(rent.overdue(day("2027-03-01")).len(), 0);
    assert_eq!(rent.skip_overdue(day("2027-03-01")), None);
    let february = rent.occurrence(period("2027-02")).unwrap();
    assert_eq!(*february.standing().state(), State::Skipped);
    let pending = rent.pending(day("2027-03-31"));
    assert_eq!(pending.len(), 1);
}

#[test]
fn an_undone_skip_returns_the_occurrence_to_pending_and_only_a_skipped_one_has_it() {
    let rent = late(Reach::FromStart);
    let none = rent.undo_skip(period("2027-02"), day("2027-03-01"));
    assert_eq!(none, Err(RecurrenceError::OccurrenceNotSkipped));
    let event = rent.skip(period("2027-02"));
    let rent = after(rent, event);
    let again = rent.skip(period("2027-02"));
    assert_eq!(again, Err(RecurrenceError::OccurrenceSkipped));

    let event = rent.undo_skip(period("2027-02"), day("2027-03-01"));
    let rent = after(rent, event);

    let found = rent.occurrence(period("2027-02")).unwrap();
    assert!(found.standing().is_pending());
    assert!(found.is_overdue(day("2027-03-01")));
}

#[test]
fn an_occurrence_still_to_come_takes_every_change() {
    let rent = late(Reach::FromToday);
    let far = period("2028-06");

    assert!(rent.adjust(far, valued(900)).is_ok());
    assert!(rent.skip(far).is_ok());
    let confirmed = rent.confirm(far, entry()).unwrap().unwrap();
    let rent = after(rent, Ok(confirmed));

    let found = rent.occurrence(far).unwrap();
    assert_eq!(found.date(), day("2028-06-10"));
    assert!(!found.standing().is_pending());
}
