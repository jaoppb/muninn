//! Refunds and changes of the card's days, made on each side of a person's midnight.

use serde_json::json;

use super::{
    FEB_10, IN_SAO_PAULO, IN_TOKYO, LATER_REFUND, REFUND, SAO_PAULO, Signed, TOKYO, buyer,
    instant_of, world,
};

/// Zones east and west of UTC, and when 2026-02-10 begins in each.
const SIDES: [(&str, i64); 2] = [(TOKYO, IN_TOKYO), (SAO_PAULO, IN_SAO_PAULO)];

/// Refunds on each side of midnight in `zone`.
fn refunding(zone: &str, midnight: i64) {
    let (server, clock) = world().unwrap();
    let mut her = buyer(&server).unwrap();
    her.choose(zone, 0).unwrap();
    clock.set(instant_of(midnight.saturating_sub(1)));
    her.again().unwrap();
    let before = her.refund(REFUND, 100).unwrap();
    assert_eq!(before, json!("2026-02-10"), "{zone}");
    clock.set(instant_of(midnight));
    her.again().unwrap();
    let after = her.refund(LATER_REFUND, 50).unwrap();
    assert_eq!(after, json!("2026-03-10"), "{zone}");
    agreeing(&her, zone);
}

/// The month view and the statements tell the same.
fn agreeing(her: &Signed<'_>, zone: &str) {
    let february = her.due("2026-02").unwrap();
    let closed = [json!("2026-02-10"), json!("closed"), json!(200)];
    assert_eq!(february, closed, "{zone}");
    assert_eq!(february, her.told("2026-02-10").unwrap(), "{zone}");
    let march = her.due("2026-03").unwrap();
    assert_eq!(march, her.told("2026-03-10").unwrap(), "{zone}");
}

#[test]
fn a_refund_falls_in_the_statement_open_on_the_day_of_its_owner() {
    for (zone, midnight) in SIDES {
        refunding(zone, midnight);
    }
}

/// Changes the card's days at `instant`: the statement of the purchase then closes on `first`.
fn redated(zone: &str, instant: i64, first: (&str, &str)) {
    let (server, clock) = world().unwrap();
    let mut her = buyer(&server).unwrap();
    her.choose(zone, 0).unwrap();
    clock.set(instant_of(instant));
    her.again().unwrap();
    her.close_on_the_20th().unwrap();
    let oldest = her.statements().unwrap().pop().unwrap();
    assert_eq!(oldest, (json!(first.0), json!(first.1)), "{zone}");
    let told = her.told(first.0).unwrap();
    assert_eq!(her.due("2026-02").unwrap(), told, "{zone}");
}

#[test]
fn new_days_of_a_card_move_only_a_statement_still_open_on_the_day_of_its_owner() {
    for (zone, midnight) in SIDES {
        redated(zone, midnight.saturating_sub(1), ("2026-02-20", "open"));
        redated(zone, midnight, ("2026-02-10", "closed"));
    }
}

#[test]
fn new_days_right_after_a_move_west_move_no_closed_statement() {
    let (server, clock) = world().unwrap();
    let mut her = buyer(&server).unwrap();
    clock.set(instant_of(FEB_10));
    her.again().unwrap();
    let before = her.told("2026-02-10").unwrap();
    assert_eq!(before[1], json!("closed"));
    // It is still the 9th in São Paulo, and her day does not go back to it.
    her.choose(SAO_PAULO, 0).unwrap();
    her.close_on_the_20th().unwrap();
    assert_eq!(her.told("2026-02-10").unwrap(), before);
}
