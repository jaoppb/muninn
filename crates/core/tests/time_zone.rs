//! Time zones and the day an instant falls on in them.

use muninn_core::calendar::{CalendarDate, Instant, TimeZone, UnknownTimeZone};

/// 2026-03-10T01:30:00Z.
const EARLY_MARCH_10: Instant = Instant::from_unix_millis(1_773_106_200_000);

fn zone(name: &str) -> TimeZone {
    name.parse().unwrap_or_else(|_| TimeZone::utc())
}

#[test]
fn an_instant_falls_on_another_day_west_of_utc() {
    let west = zone("America/Sao_Paulo").date_at(EARLY_MARCH_10);

    assert_eq!(west, "2026-03-09".parse::<CalendarDate>().expect("a date"));
    assert_eq!(
        TimeZone::utc().date_at(EARLY_MARCH_10),
        EARLY_MARCH_10.utc_date()
    );
}

#[test]
fn midnight_follows_summer_time() {
    let new_york = zone("America/New_York");
    // Midnight of 2026-03-08 is 05:00Z, and of 2026-03-09, after the change, 04:00Z.
    let before = Instant::from_unix_millis(1_772_945_999_999);
    let after = Instant::from_unix_millis(1_773_028_800_000);

    assert_eq!(new_york.date_at(before).to_string(), "2026-03-07");
    assert_eq!(new_york.date_at(after).to_string(), "2026-03-09");
}

#[test]
fn a_name_is_kept_as_the_database_spells_it() {
    assert_eq!(zone("america/sao_paulo").name(), "America/Sao_Paulo");
    assert_eq!(zone("utc").name(), "UTC");
}

#[test]
fn an_unknown_name_is_refused() {
    for name in [
        "",
        "Mars/Olympus",
        "Etc/Unknown",
        "+03:00",
        "America/Sao Paulo",
    ] {
        assert_eq!(name.parse::<TimeZone>(), Err(UnknownTimeZone), "{name}");
    }
}

#[test]
fn every_listed_name_is_accepted() {
    let names = TimeZone::names();

    assert!(names.contains(&"Asia/Tokyo".to_owned()));
    assert!(names.contains(&"UTC".to_owned()));
    assert!(names.iter().all(|name| name.parse::<TimeZone>().is_ok()));
}
