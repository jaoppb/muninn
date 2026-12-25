//! What the month says of an early payment.

use serde_json::json;

use super::{World, prepaid, world};

/// What left the accounts, and what the statement due still asks and says.
const DUE_IN_FEBRUARY: [&str; 3] = [
    "leftAccounts/total/minorUnits",
    "statementsDue/0/amounts/outstanding/minorUnits",
    "statementsDue/0/status",
];

#[test]
fn the_month_counts_an_early_payment_as_it_leaves_the_account() {
    let World { server, .. } = world().unwrap();
    let her = prepaid(&server).unwrap();
    let found = DUE_IN_FEBRUARY.map(|path| {
        let pointer = format!("/currencies/0/{path}");
        her.value("/months/2026-02", &pointer).unwrap()
    });
    assert_eq!(found, [json!(10_000), json!(0), json!("open")]);
}
