//! What an edit changes and what it leaves.

use muninn_core::calendar::Weekday;
use muninn_recurrences::domain::{Boundary, EditRequest, Limit, RecurrenceError, Rhythm};

use super::support::{dates, day, declared, edited, edited_with, monthly, plan, weekly};

#[test]
fn an_edit_changes_only_the_dates_from_the_chosen_day_and_a_later_one_overrides() {
    let rent = declared(monthly(1, 10), Limit::Never, "2027-01-01");
    let moved = edited(rent, monthly(1, 20), "2027-03-01");

    assert_eq!(
        dates(&moved, "2027-01-01", "2027-04-30"),
        ["2027-01-10", "2027-02-10", "2027-03-20", "2027-04-20"]
    );

    let again = edited(moved, monthly(1, 5), "2027-02-01");

    assert_eq!(
        dates(&again, "2027-01-01", "2027-04-30"),
        ["2027-01-10", "2027-02-05", "2027-03-05", "2027-04-05"]
    );
}

#[test]
fn a_month_split_by_the_chosen_day_keeps_the_old_date_unless_told_otherwise() {
    let rent = declared(monthly(1, 20), Limit::Never, "2027-01-01");
    let request = EditRequest::new(plan(monthly(1, 5), Limit::Never), day("2027-02-10"));

    let old = edited_with(rent.clone(), request.clone());
    let new = edited_with(rent, request.keeping(Boundary::NewDate));

    assert_eq!(
        dates(&old, "2027-02-01", "2027-03-31"),
        ["2027-02-20", "2027-03-05"]
    );
    assert_eq!(
        dates(&new, "2027-02-01", "2027-03-31"),
        ["2027-02-05", "2027-03-05"]
    );
}

#[test]
fn a_month_already_past_is_not_given_twice() {
    let rent = declared(monthly(1, 5), Limit::Never, "2027-01-01");
    let moved = edited(rent, monthly(1, 20), "2027-02-10");

    assert_eq!(
        dates(&moved, "2027-02-01", "2027-03-31"),
        ["2027-02-05", "2027-03-20"]
    );
}

#[test]
fn the_rhythm_is_kept_when_the_interval_stays_and_restarts_when_asked() {
    let rent = declared(monthly(2, 10), Limit::Never, "2027-01-01");
    let request = EditRequest::new(plan(monthly(2, 15), Limit::Never), day("2027-02-01"));

    let kept = edited_with(rent.clone(), request.clone());
    let restarted = edited_with(rent, request.counting(Some(Rhythm::Restart)));

    assert_eq!(
        dates(&kept, "2027-01-01", "2027-06-30"),
        ["2027-01-10", "2027-03-15", "2027-05-15"]
    );
    assert_eq!(
        dates(&restarted, "2027-01-01", "2027-06-30"),
        ["2027-01-10", "2027-02-15", "2027-04-15", "2027-06-15"]
    );
}

#[test]
fn a_restart_counts_from_the_next_month_when_the_old_date_stays() {
    let rent = declared(monthly(1, 5), Limit::Never, "2027-01-01");
    let moved = edited(rent, monthly(2, 20), "2027-02-10");

    assert_eq!(
        dates(&moved, "2027-02-01", "2027-06-30"),
        ["2027-02-05", "2027-03-20", "2027-05-20"]
    );
}

#[test]
fn switching_between_weeks_and_months_restarts_from_the_chosen_day() {
    let market = declared(weekly(1, Weekday::Monday), Limit::Never, "2027-01-01");
    let request = EditRequest::new(plan(monthly(1, 15), Limit::Never), day("2027-01-13"));
    let keeping = request.clone().counting(Some(Rhythm::Keep));

    assert_eq!(market.edit(keeping), Err(RecurrenceError::NoRhythmToKeep));
    let moved = edited_with(market, request);

    assert_eq!(
        dates(&moved, "2027-01-01", "2027-02-28"),
        ["2027-01-04", "2027-01-11", "2027-01-15", "2027-02-15"]
    );
}
