//! What a purchase voided, lowered or refunded after an early payment leaves behind.

use axum::http::StatusCode;
use muninn_shared::clock::ManualClock;
use serde_json::{Value, json};

use super::{
    EXPENSE, FIRST, NEXT, OPEN, Outcome, REFUND, SECOND, Signed, World, close, expense, payment,
    prepaid, statement_path, world,
};

/// The open statement and the next one, before and after February's closes.
fn across_closing(her: &Signed<'_>, clock: &ManualClock) -> Outcome<[Value; 3]> {
    let before = her.sums(NEXT)?;
    close(clock);
    Ok([before, her.sums(OPEN)?, her.sums(NEXT)?])
}

fn surplus(total: i64, over: i64) -> [Value; 3] {
    let below = 0_i64.saturating_sub(over);
    [
        json!([0, 0, 0, 0, "open"]),
        json!([total, 10_000, below, 0, "paid"]),
        json!([below, 0, below, over, "open"]),
    ]
}

#[test]
fn a_purchase_voided_after_an_early_payment_leaves_a_credit() {
    let World { server, clock } = world().unwrap();
    let her = prepaid(&server).unwrap();
    let void = format!("PUT /expenses/{EXPENSE}/voided");
    let voided = her.change((&void, 1), Value::Null).unwrap();
    assert_eq!(voided.status, StatusCode::OK, "{:?}", voided.body);
    assert_eq!(across_closing(&her, &clock).unwrap(), surplus(0, 10_000));
}

#[test]
fn a_purchase_lowered_after_an_early_payment_leaves_a_credit() {
    let World { server, clock } = world().unwrap();
    let her = prepaid(&server).unwrap();
    let mut lower = expense(8_000);
    lower.as_object_mut().unwrap().remove("id");
    let amend = format!("PUT /expenses/{EXPENSE}");
    let lowered = her.change((&amend, 1), lower).unwrap();
    assert_eq!(lowered.status, StatusCode::OK, "{:?}", lowered.body);
    assert_eq!(across_closing(&her, &clock).unwrap(), surplus(8_000, 2_000));
}

#[test]
fn a_purchase_refunded_after_an_early_payment_leaves_a_credit() {
    let World { server, clock } = world().unwrap();
    let her = prepaid(&server).unwrap();
    let refund = json!({"id": REFUND, "expenseId": EXPENSE,
        "value": {"minorUnits": 2_000}, "date": "2026-02-05"});
    let made = her.post("/refunds", refund).unwrap();
    assert_eq!(made.status, StatusCode::CREATED, "{:?}", made.body);
    assert_eq!(across_closing(&her, &clock).unwrap(), surplus(8_000, 2_000));
}

/// The total and the outstanding amount of the first statement due in March.
fn due_in_march(her: &Signed<'_>) -> Outcome<[Value; 2]> {
    let month = "/months/2026-03";
    Ok([
        her.value(
            month,
            "/currencies/0/statementsDue/0/amounts/total/minorUnits",
        )?,
        her.value(
            month,
            "/currencies/0/statementsDue/0/amounts/outstanding/minorUnits",
        )?,
    ])
}

#[test]
fn the_month_takes_a_surplus_off_the_next_statement_due() {
    let World { server, clock } = world().unwrap();
    let her = prepaid(&server).unwrap();
    let refund = json!({"id": REFUND, "expenseId": EXPENSE,
        "value": {"minorUnits": 2_000}, "date": "2026-02-05"});
    her.post("/refunds", refund).unwrap();
    close(&clock);
    let mut later = expense(5_000);
    later["id"] = json!(SECOND);
    later["date"] = json!("2026-02-12");
    her.post("/expenses", later).unwrap();
    assert_eq!(due_in_march(&her).unwrap(), [json!(3_000), json!(3_000)]);
}

#[test]
fn voiding_an_early_payment_after_the_next_statement_was_paid_reopens_it() {
    let World { server, clock } = world().unwrap();
    let her = prepaid(&server).unwrap();
    let void = format!("PUT /expenses/{EXPENSE}/voided");
    her.change((&void, 1), Value::Null).unwrap();
    let mut later = expense(15_000);
    later["id"] = json!(REFUND);
    later["date"] = json!("2026-02-12");
    close(&clock);
    her.post("/expenses", later).unwrap();
    let second = payment(SECOND, 5_000, "2026-02-12");
    let paid = her.pay((NEXT, 2), second);
    assert_eq!(paid.unwrap().status, StatusCode::CREATED);
    let payment_path = format!("{}/payments/{FIRST}", statement_path(OPEN));
    let line = format!("PUT {payment_path}/voided");
    let voided = her.change((&line, 3), Value::Null).unwrap();
    assert_eq!(voided.status, StatusCode::OK);
    let reopened = json!([15_000, 5_000, 10_000, 0, "open"]);
    assert_eq!(her.sums(NEXT).unwrap(), reopened);
}
