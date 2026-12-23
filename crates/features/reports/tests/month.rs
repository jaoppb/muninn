//! How a month is written and where it ends.

use muninn_reports::domain::{InvalidMonth, Month};

#[test]
fn a_month_ends_on_its_last_day() {
    for (month, last) in [
        ("2024-02", "2024-02-29"),
        ("2026-02", "2026-02-28"),
        ("2026-04", "2026-04-30"),
        ("2026-12", "2026-12-31"),
    ] {
        let found: Month = month.parse().unwrap();
        assert_eq!(found.last().to_string(), last);
        assert_eq!(found.to_string(), month);
    }
}

#[test]
fn a_month_is_written_with_a_four_digit_year_and_a_two_digit_month() {
    for wrong in ["2026", "2026-1", "2026-13", "2026-01-01", "26-01", ""] {
        assert_eq!(wrong.parse::<Month>(), Err(InvalidMonth), "{wrong}");
    }
}
