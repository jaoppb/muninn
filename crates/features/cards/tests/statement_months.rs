//! The month a statement is named by: that of its due day, by the days it was made with.

use muninn_cards::domain::{Cycle, CycleChange, CycleHistory, DayOfMonth};
use muninn_core::calendar::{CalendarDate, Month};

type Outcome<T> = Result<T, Box<dyn std::error::Error>>;

fn date(text: &str) -> Outcome<CalendarDate> {
    Ok(text.parse()?)
}

/// A history of `(day it was set, closing day, due day)` changes.
fn history(changes: &[(&str, i64, i64)]) -> Outcome<CycleHistory> {
    let changes = changes.iter().map(|(set_on, closing, due)| {
        let cycle = Cycle::new(DayOfMonth::new(*closing)?, DayOfMonth::new(*due)?);
        Ok(CycleChange::new(date(set_on)?, cycle))
    });
    Ok(CycleHistory::new(changes.collect::<Outcome<_>>()?))
}

/// The months of the first `count` statements closing after `date_text`.
fn months(changes: &[(&str, i64, i64)], date_text: &str, count: usize) -> Outcome<Vec<String>> {
    let history = history(changes)?;
    let closings = history.closings_after(date(date_text)?).take(count);
    let months = closings.map(|closing| history.month_of(closing).ok_or("no month"));
    let months = months.collect::<Result<Vec<_>, _>>()?;
    Ok(months.iter().map(ToString::to_string).collect())
}

#[test]
fn a_due_day_after_the_closing_day_names_the_month_the_statement_closes_in() {
    let found = months(&[("2026-01-01", 10, 17)], "2026-11-15", 3);
    assert_eq!(found.unwrap(), ["2026-12", "2027-01", "2027-02"]);
}

#[test]
fn a_due_day_up_to_the_closing_day_names_the_month_after() {
    let found = months(&[("2026-01-01", 10, 10)], "2026-11-15", 2);
    assert_eq!(found.unwrap(), ["2027-01", "2027-02"]);
}

/// Whether each of the months follows the one before it.
fn consecutive(found: &[String]) -> Outcome<bool> {
    let months = found.iter().map(|text| text.parse::<Month>());
    let months = months.collect::<Result<Vec<_>, _>>()?;
    let mut pairs = months.windows(2);
    Ok(pairs.all(|pair| match pair {
        [before, after] => before.following() == Some(*after),
        _ => false,
    }))
}

/// Whether 26 statements in a row are named by 26 months in a row.
fn one_a_month(closing: i64, due: i64) -> Outcome<bool> {
    let found = months(&[("2025-01-01", closing, due)], "2025-12-31", 26)?;
    consecutive(&found)
}

#[test]
fn with_unchanged_days_every_month_names_one_statement_however_short() {
    let days = [1, 28, 29, 30, 31];
    let cycles = days
        .iter()
        .flat_map(|closing| days.map(|due| (*closing, due)));
    let broken = cycles.filter(|(closing, due)| !one_a_month(*closing, *due).unwrap());
    assert_eq!(broken.collect::<Vec<_>>(), []);
}

#[test]
fn a_statement_closed_before_a_change_keeps_its_month() {
    let changed = [("2026-01-01", 10, 17), ("2026-02-12", 10, 5)];
    let found = months(&changed, "2026-01-15", 3);
    // March closes under the new days, so no statement is March's.
    assert_eq!(found.unwrap(), ["2026-02", "2026-04", "2026-05"]);
}

#[test]
fn a_change_of_days_may_name_two_statements_alike() {
    let changed = [("2026-01-01", 5, 15), ("2027-01-10", 20, 28)];
    let found = months(&changed, "2026-12-31", 3);
    assert_eq!(found.unwrap(), ["2027-01", "2027-01", "2027-02"]);
}
