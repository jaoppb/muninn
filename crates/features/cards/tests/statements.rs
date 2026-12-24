//! Which statement a purchase is on, around month ends, short months and changes of the closing
//! day.

use muninn_cards::domain::{Cycle, CycleChange, CycleHistory, DayOfMonth};
use muninn_core::calendar::CalendarDate;

type Outcome<T> = Result<T, Box<dyn std::error::Error>>;

fn date(text: &str) -> Outcome<CalendarDate> {
    Ok(text.parse()?)
}

/// A history of `(day it was set, closing day)` changes.
fn history(changes: &[(&str, i64)]) -> Outcome<CycleHistory> {
    let changes = changes.iter().map(|(set_on, day)| {
        let cycle = Cycle::new(DayOfMonth::new(*day)?, DayOfMonth::new(1)?);
        Ok(CycleChange::new(date(set_on)?, cycle))
    });
    Ok(CycleHistory::new(changes.collect::<Outcome<_>>()?))
}

/// The closing date of the statement of each purchase, empty when there is none.
fn closings(changes: &[(&str, i64)], purchases: &[&str]) -> Outcome<Vec<String>> {
    let history = history(changes)?;
    let found = purchases.iter().map(|purchase| {
        let closing = history.closing_after(date(purchase)?);
        Ok(closing.map_or_else(String::new, |closing| closing.to_string()))
    });
    found.collect()
}

#[test]
fn a_purchase_on_the_closing_day_goes_to_the_next_statement() {
    let found = closings(
        &[("2026-01-01", 10)],
        &["2026-01-09", "2026-01-10", "2026-12-10"],
    );
    assert_eq!(found.unwrap(), ["2026-01-10", "2026-02-10", "2027-01-10"]);
}

#[test]
fn a_month_without_the_closing_day_closes_on_its_last_day() {
    let purchases = [
        "2026-01-30",
        "2026-01-31",
        "2026-02-27",
        "2026-02-28",
        "2028-02-28",
        "2026-04-29",
        "2026-04-30",
    ];
    let closing = [
        "2026-01-31",
        "2026-02-28",
        "2026-02-28",
        "2026-03-31",
        "2028-02-29",
        "2026-04-30",
        "2026-05-31",
    ];
    let found = closings(&[("2026-01-01", 31)], &purchases);
    assert_eq!(found.unwrap(), closing);
}

#[test]
fn a_purchase_from_before_the_card_was_registered_follows_its_first_day() {
    let found = closings(&[("2026-03-01", 10)], &["2025-06-15"]);
    assert_eq!(found.unwrap(), ["2025-07-10"]);
}

#[test]
fn a_new_closing_day_applies_from_the_next_closing_after_the_change() {
    let found = closings(
        &[("2025-01-01", 10), ("2026-01-12", 20)],
        &["2026-01-09", "2026-01-10", "2026-01-19", "2026-01-20"],
    );
    let closing = ["2026-01-10", "2026-01-20", "2026-01-20", "2026-02-20"];
    assert_eq!(found.unwrap(), closing);
}

#[test]
fn a_statement_already_closed_on_the_day_of_the_change_keeps_its_date() {
    let found = closings(
        &[("2025-01-01", 10), ("2026-01-10", 20)],
        &["2026-01-09", "2026-01-10"],
    );
    assert_eq!(found.unwrap(), ["2026-01-10", "2026-01-20"]);
}

#[test]
fn an_earlier_closing_day_waits_for_its_next_date() {
    let found = closings(
        &[("2025-01-01", 20), ("2026-01-12", 5)],
        &["2025-12-19", "2025-12-20", "2026-01-30"],
    );
    assert_eq!(found.unwrap(), ["2025-12-20", "2026-02-05", "2026-02-05"]);
}

#[test]
fn no_history_places_no_purchase() {
    let found = closings(&[], &["2026-01-01"]);
    assert_eq!(found.unwrap(), [""]);
}
