//! When a statement is due: the card's due day after the closing date, moved to a day banks
//! settle on.

use muninn_cards::domain::{
    Cycle, CycleChange, CycleHistory, DayOfMonth, is_business_day, next_business_day,
};
use muninn_core::calendar::CalendarDate;

type Outcome<T> = Result<T, Box<dyn std::error::Error>>;

fn date(text: &str) -> Outcome<CalendarDate> {
    Ok(text.parse()?)
}

fn change(set_on: &str, closing: i64, due: i64) -> Outcome<CycleChange> {
    let cycle = Cycle::new(DayOfMonth::new(closing)?, DayOfMonth::new(due)?);
    Ok(CycleChange::new(date(set_on)?, cycle))
}

fn due(history: &CycleHistory, closing: &str) -> Outcome<String> {
    let found = history.due_after(date(closing)?).ok_or("no due date")?;
    Ok(found.to_string())
}

#[test]
fn weekends_and_national_banking_holidays_are_not_business_days() {
    let closed = [
        "2026-01-01",
        "2026-02-16",
        "2026-02-17",
        "2026-04-03",
        "2026-04-21",
        "2026-05-01",
        "2026-06-04",
        "2026-09-07",
        "2026-10-12",
        "2026-11-02",
        "2026-11-15",
        "2026-11-20",
        "2026-12-25",
        "2026-03-07",
        "2026-03-08",
        "2025-03-03",
        "2025-04-18",
    ];
    for day in closed {
        assert!(!is_business_day(date(day).unwrap()), "{day}");
    }
    for day in ["2026-02-18", "2026-04-02", "2026-03-06", "2023-11-20"] {
        assert!(is_business_day(date(day).unwrap()), "{day}");
    }
}

#[test]
fn a_day_that_is_not_one_moves_to_the_next_that_is() {
    let found = next_business_day(date("2026-02-14").unwrap());
    assert_eq!(found, date("2026-02-18").unwrap());
}

#[test]
fn a_statement_is_due_on_the_first_due_day_after_it_closes() {
    let history = CycleHistory::new(vec![change("2025-01-01", 10, 17).unwrap()]);
    assert_eq!(due(&history, "2026-03-10").unwrap(), "2026-03-17");
    let history = CycleHistory::new(vec![change("2025-01-01", 25, 5).unwrap()]);
    assert_eq!(due(&history, "2026-05-25").unwrap(), "2026-06-05");
}

#[test]
fn a_due_day_on_a_holiday_moves_past_it() {
    let history = CycleHistory::new(vec![change("2025-01-01", 20, 25).unwrap()]);
    assert_eq!(due(&history, "2026-12-20").unwrap(), "2026-12-28");
}

#[test]
fn a_due_day_change_leaves_the_statements_already_closed() {
    let changes = [
        change("2025-01-01", 10, 17).unwrap(),
        change("2026-03-12", 10, 20).unwrap(),
    ];
    let history = CycleHistory::new(changes.to_vec());
    assert_eq!(due(&history, "2026-03-10").unwrap(), "2026-03-17");
    assert_eq!(due(&history, "2026-04-10").unwrap(), "2026-04-20");
}
