//! Which statement a purchase is on, around month ends, short months and changes of the closing
//! day.

use muninn_cards::domain::{CycleChange, CycleHistory, DayOfMonth};
use muninn_core::calendar::CalendarDate;

type Outcome = Result<(), Box<dyn std::error::Error>>;

fn date(text: &str) -> Result<CalendarDate, Box<dyn std::error::Error>> {
    Ok(text.parse()?)
}

fn change(on: &str, day: i64) -> Result<CycleChange, Box<dyn std::error::Error>> {
    Ok(CycleChange::new(date(on)?, DayOfMonth::new(day)?))
}

/// The closing date of the statement of each purchase, as `(purchase, closing)`.
fn closings(history: &CycleHistory, cases: &[(&str, &str)]) -> Outcome {
    for (purchase, closing) in cases {
        let found = history.closing_after(date(purchase)?);
        assert_eq!(found, Some(date(closing)?), "a purchase on {purchase}");
    }
    Ok(())
}

#[test]
fn a_purchase_on_the_closing_day_goes_to_the_next_statement() -> Outcome {
    let history = CycleHistory::new(vec![change("2026-01-01", 10)?]);
    closings(
        &history,
        &[
            ("2026-01-09", "2026-01-10"),
            ("2026-01-10", "2026-02-10"),
            ("2026-12-10", "2027-01-10"),
        ],
    )
}

#[test]
fn a_month_without_the_closing_day_closes_on_its_last_day() -> Outcome {
    let history = CycleHistory::new(vec![change("2026-01-01", 31)?]);
    closings(
        &history,
        &[
            ("2026-01-30", "2026-01-31"),
            ("2026-01-31", "2026-02-28"),
            ("2026-02-27", "2026-02-28"),
            ("2026-02-28", "2026-03-31"),
            ("2028-02-28", "2028-02-29"),
            ("2026-04-29", "2026-04-30"),
            ("2026-04-30", "2026-05-31"),
        ],
    )
}

#[test]
fn a_purchase_from_before_the_card_was_registered_follows_its_first_day() -> Outcome {
    let history = CycleHistory::new(vec![change("2026-03-01", 10)?]);
    closings(&history, &[("2025-06-15", "2025-07-10")])
}

#[test]
fn a_new_closing_day_applies_from_the_next_closing_after_the_change() -> Outcome {
    let history = CycleHistory::new(vec![change("2025-01-01", 10)?, change("2026-01-12", 20)?]);
    closings(
        &history,
        &[
            ("2026-01-09", "2026-01-10"),
            ("2026-01-10", "2026-01-20"),
            ("2026-01-19", "2026-01-20"),
            ("2026-01-20", "2026-02-20"),
        ],
    )
}

#[test]
fn a_statement_already_closed_on_the_day_of_the_change_keeps_its_date() -> Outcome {
    let history = CycleHistory::new(vec![change("2025-01-01", 10)?, change("2026-01-10", 20)?]);
    closings(
        &history,
        &[("2026-01-09", "2026-01-10"), ("2026-01-10", "2026-01-20")],
    )
}

#[test]
fn an_earlier_closing_day_waits_for_its_next_date() -> Outcome {
    let history = CycleHistory::new(vec![change("2025-01-01", 20)?, change("2026-01-12", 5)?]);
    closings(
        &history,
        &[
            ("2025-12-19", "2025-12-20"),
            ("2025-12-20", "2026-02-05"),
            ("2026-01-30", "2026-02-05"),
        ],
    )
}

#[test]
fn no_history_places_no_purchase() -> Outcome {
    let history = CycleHistory::new(Vec::new());
    assert_eq!(history.closing_after(date("2026-01-01")?), None);
    Ok(())
}
