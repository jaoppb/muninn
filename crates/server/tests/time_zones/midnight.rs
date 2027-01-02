//! A statement closes at midnight of its owner's day.

use super::support::server::HIM;
use super::{
    DAY, FEB_10, HOUR, IN_SAO_PAULO, IN_TOKYO, SAO_PAULO, TOKYO, buyer, instant_of, signed, world,
};

const CLOSING: &str = "2026-02-10";

#[test]
fn a_statement_closes_at_midnight_of_the_day_of_each_person() {
    let (server, clock) = world().unwrap();
    let mut her = buyer(&server).unwrap();
    let mut him = signed(&server, HIM).unwrap();
    him.bought().unwrap();
    her.choose(TOKYO, 0).unwrap();
    him.choose(SAO_PAULO, 0).unwrap();
    let mut open_at = |instant: i64| {
        clock.set(instant_of(instant));
        her.again().unwrap();
        him.again().unwrap();
        [her.open(CLOSING).unwrap(), him.open(CLOSING).unwrap()]
    };
    assert_eq!(open_at(IN_TOKYO - 1), [true, true]);
    assert_eq!(open_at(IN_TOKYO), [false, true]);
    assert_eq!(open_at(IN_SAO_PAULO - 1), [false, true]);
    assert_eq!(open_at(IN_SAO_PAULO), [false, false]);
}

#[test]
fn midnight_moves_with_summer_time() {
    let (server, clock) = world().unwrap();
    let mut her = buyer(&server).unwrap();
    her.choose("America/New_York", 0).unwrap();
    let mut open_at = |instant: i64, closing: &str| {
        clock.set(instant_of(instant));
        her.again().unwrap();
        her.open(closing).unwrap()
    };
    // Winter time, five hours behind UTC.
    assert!(open_at(FEB_10 + 5 * HOUR - 1, CLOSING));
    assert!(!open_at(FEB_10 + 5 * HOUR, CLOSING));
    // Summer time since 2026-03-08, four hours behind UTC.
    let march_10 = FEB_10 + 28 * DAY;
    assert!(open_at(march_10 + 4 * HOUR - 1, "2026-03-10"));
    assert!(!open_at(march_10 + 4 * HOUR, "2026-03-10"));
}
