//! Calendar date behaviour.

use muninn_core::calendar::{CalendarDate, DateError, Instant};
use proptest::prelude::*;

proptest! {
    #[test]
    fn a_written_date_reads_back(year in 0_u16..=9999, month in 1_u8..=12, day in 1_u8..=28) {
        let date = CalendarDate::new(year, month, day).unwrap();
        prop_assert_eq!(date.to_string().parse(), Ok(date));
    }
}

#[test]
fn leap_days_exist_only_in_leap_years() {
    assert!("2028-02-29".parse::<CalendarDate>().is_ok());
    assert_eq!(
        "2027-02-29".parse::<CalendarDate>(),
        Err(DateError::OutOfRange)
    );
    assert_eq!(CalendarDate::new(10_000, 1, 1), Err(DateError::OutOfRange));
}

#[test]
fn only_the_full_iso_form_is_read() {
    for text in [
        "2026-1-01",
        "26-01-01",
        "2026/01/01",
        "+026-01-01",
        "2026-01-01T",
    ] {
        assert_eq!(text.parse::<CalendarDate>(), Err(DateError::Malformed));
    }
}

#[test]
fn an_instant_is_on_the_utc_day_it_falls_in() {
    let day_of = |millis| Instant::from_unix_millis(millis).utc_date().to_string();
    assert_eq!(day_of(0), "1970-01-01");
    assert_eq!(day_of(86_399_999), "1970-01-01");
    assert_eq!(day_of(86_400_000), "1970-01-02");
    assert_eq!(day_of(-1), "1969-12-31");
}

#[test]
fn an_instant_is_written_as_rfc_3339_in_utc_with_milliseconds() {
    let written = |millis| Instant::from_unix_millis(millis).to_string();
    assert_eq!(written(0), "1970-01-01T00:00:00.000Z");
    assert_eq!(written(1_773_145_805_007), "2026-03-10T12:30:05.007Z");
    assert_eq!(written(-1), "1969-12-31T23:59:59.999Z");
}

#[test]
fn a_week_reads_back_from_its_text() {
    for text in ["2027-W01", "2026-W53", "2027-W52", "2024-W01"] {
        let week: muninn_core::calendar::Week = text.parse().unwrap();
        assert_eq!(week.to_string(), text);
    }
    let first: muninn_core::calendar::Week = "2027-W01".parse().unwrap();
    assert_eq!(first.monday().to_string(), "2027-01-04");
}

#[test]
fn a_text_that_is_not_a_week_is_refused() {
    for text in [
        "2027-W53", "2027-W00", "2027-W1", "2027-01", "2027-W", "W01", "",
    ] {
        assert!(
            text.parse::<muninn_core::calendar::Week>().is_err(),
            "{text}"
        );
    }
}
