//! The dates a rule, a limit and a pause give.

use muninn_core::calendar::Weekday;
use muninn_recurrences::domain::{EditRequest, Limit, RecurrenceError, RecurrenceStatus, Times};

use super::support::{after, dates, day, declared, keeping, monthly, plan, stopped, weekly};

#[test]
fn a_day_a_month_lacks_falls_on_its_last_day() {
    let rent = declared(monthly(1, 31), Limit::Never, "2027-01-01");

    assert_eq!(
        dates(&rent, "2027-01-01", "2027-05-31"),
        [
            "2027-01-31",
            "2027-02-28",
            "2027-03-31",
            "2027-04-30",
            "2027-05-31"
        ]
    );
}

#[test]
fn february_has_its_twenty_ninth_in_a_leap_year() {
    let rent = declared(monthly(12, 29), Limit::Never, "2027-02-01");

    assert_eq!(
        dates(&rent, "2027-01-01", "2029-12-31"),
        ["2027-02-28", "2028-02-29", "2029-02-28"]
    );
}

#[test]
fn a_monthly_rule_starts_on_the_first_matching_day_and_counts_from_it() {
    let rent = declared(monthly(2, 5), Limit::Never, "2027-01-06");

    assert_eq!(
        dates(&rent, "2027-01-01", "2027-06-30"),
        ["2027-02-05", "2027-04-05", "2027-06-05"]
    );
}

#[test]
fn a_weekly_rule_crosses_the_year_by_iso_weeks() {
    // 2026-12-31 is a Thursday of week 2026-W53.
    let market = declared(weekly(2, Weekday::Monday), Limit::Never, "2026-12-31");

    let found = market.dates(day("2027-01-01"), day("2027-01-31"));
    let seen: Vec<_> = found
        .iter()
        .map(|found| (found.period().to_string(), found.date().to_string()))
        .collect();

    assert_eq!(
        seen,
        [
            ("2027-W01".to_owned(), "2027-01-04".to_owned()),
            ("2027-W03".to_owned(), "2027-01-18".to_owned()),
        ]
    );
}

#[test]
fn a_sunday_belongs_to_the_week_that_started_on_monday() {
    let cleaning = declared(weekly(1, Weekday::Sunday), Limit::Never, "2027-01-01");

    let found = cleaning.dates(day("2027-01-01"), day("2027-01-03"));

    assert_eq!(found.first().unwrap().period().to_string(), "2026-W53");
}

#[test]
fn an_end_date_is_included_and_a_count_stops_after_it() {
    let until = declared(
        monthly(1, 10),
        Limit::Until(day("2027-03-10")),
        "2027-01-01",
    );
    let times = declared(
        monthly(1, 10),
        Limit::Times(Times::new(2).unwrap()),
        "2027-01-01",
    );

    assert_eq!(dates(&until, "2027-01-01", "2027-12-31").len(), 3);
    assert_eq!(
        dates(&times, "2027-01-01", "2027-12-31"),
        ["2027-01-10", "2027-02-10"]
    );
    assert_eq!(times.next_date(day("2027-03-01")), None);
}

#[test]
fn a_pause_drops_dates_that_do_not_use_up_the_count() {
    let limit = Limit::Times(Times::new(3).unwrap());
    let rent = declared(monthly(1, 10), limit, "2027-01-01");
    let event = rent.pause(keeping("2027-02-10"));
    let paused = stopped(rent, event);

    assert_eq!(paused.status(), RecurrenceStatus::Paused);
    assert_eq!(paused.next_date(day("2027-02-10")), None);

    let event = paused.resume(day("2027-03-11"));
    let resumed = after(paused, event);

    assert_eq!(
        dates(&resumed, "2027-01-01", "2027-12-31"),
        ["2027-01-10", "2027-04-10", "2027-05-10"]
    );
}

#[test]
fn a_date_dropped_by_a_pause_comes_back_when_resumed_the_same_day() {
    let rent = declared(monthly(1, 10), Limit::Never, "2027-01-01");
    let event = rent.pause(keeping("2027-02-10"));
    let paused = stopped(rent, event);
    let event = paused.resume(day("2027-02-10"));
    let resumed = after(paused, event);

    assert_eq!(
        resumed.next_date(day("2027-02-10")),
        Some(day("2027-02-10"))
    );
}

#[test]
fn an_ended_recurrence_gives_nothing_from_that_day_and_accepts_no_change() {
    let rent = declared(monthly(1, 10), Limit::Never, "2027-01-01");
    let event = rent.end(keeping("2027-02-10"));
    let ended = stopped(rent, event);

    assert_eq!(ended.status(), RecurrenceStatus::Ended);
    assert_eq!(dates(&ended, "2027-01-01", "2027-12-31"), ["2027-01-10"]);
    assert_eq!(ended.resume(day("2027-03-01")), Err(RecurrenceError::Ended));
    let request = EditRequest::new(plan(monthly(1, 5), Limit::Never), day("2027-03-01"));
    assert_eq!(ended.edit(request), Err(RecurrenceError::Ended));
}
