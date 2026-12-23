//! Carrying, voiding, changing the due date, and what is refused.

use axum::http::StatusCode;
use serde_json::json;

use super::support::server::{HER, HIM, refused};
use super::{CARD, EXPENSE, PAYMENT, closed, payment, signed, statement_path, world};

#[test]
fn a_carry_is_a_line_on_the_next_statement_until_the_payment_is_voided() {
    let (server, clock) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    closed(&clock);
    let paid = her
        .pay("2026-02-10", payment(5_000, Some(5_100), 1))
        .unwrap();
    assert_eq!(paid.body["status"], "paid", "{:?}", paid.body);
    assert_eq!(paid.body["payments"][0]["carried"]["minorUnits"], 5_100);
    let next = statement_path("2026-03-10");
    assert_eq!(her.value(&next, "/carried/minorUnits").unwrap(), 5_100);
    let void = format!("{}/void-payment", statement_path("2026-02-10"));
    let body = json!({"paymentId": PAYMENT, "version": 2});
    let undone = her.post(&void, body).unwrap();
    assert_eq!(undone.body["status"], "closed", "{:?}", undone.body);
    assert_eq!(her.value(&next, "/carried/minorUnits").unwrap(), 0);
    let body = json!({"paymentId": PAYMENT, "version": 3});
    let again = her.post(&void, body).unwrap();
    refused(&again, StatusCode::CONFLICT, "payment_voided");
}

#[test]
fn a_payment_outside_the_rules_names_what_is_wrong() {
    let (server, clock) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    let early = her.pay("2026-02-10", payment(100, None, 1)).unwrap();
    refused(&early, StatusCode::UNPROCESSABLE_ENTITY, "statement_open");
    closed(&clock);
    let unprocessable = StatusCode::UNPROCESSABLE_ENTITY;
    let over = her.pay("2026-02-10", payment(9_801, None, 1)).unwrap();
    refused(&over, unprocessable, "payment_exceeds_outstanding");
    let low = her
        .pay("2026-02-10", payment(5_000, Some(4_799), 1))
        .unwrap();
    refused(&low, unprocessable, "carry_below_remainder");
    let mut before = payment(100, None, 1);
    before["date"] = json!("2026-02-09");
    let before = her.pay("2026-02-10", before).unwrap();
    refused(&before, unprocessable, "payment_before_closing");
    let mut stranger = payment(100, None, 1);
    stranger["accountId"] = json!(EXPENSE);
    let stranger = her.pay("2026-02-10", stranger).unwrap();
    refused(&stranger, unprocessable, "unknown_account");
    let stale = her.pay("2026-02-10", payment(100, None, 7)).unwrap();
    refused(&stale, StatusCode::CONFLICT, "version_conflict");
    let none = her.get(&statement_path("2026-02-11")).unwrap();
    refused(&none, StatusCode::NOT_FOUND, "not_found");
}

#[test]
fn a_due_date_is_changed_for_one_statement() {
    let (server, _) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    let change = format!("{}/change-due-date", statement_path("2026-02-10"));
    let body = json!({"dueDate": "2026-02-21", "version": 1});
    let changed = her.post(&change, body).unwrap();
    assert_eq!(changed.body["dueDate"], "2026-02-21", "{:?}", changed.body);
    let body = json!({"dueDate": "2026-02-09", "version": 2});
    let early = her.post(&change, body).unwrap();
    refused(
        &early,
        StatusCode::UNPROCESSABLE_ENTITY,
        "due_date_before_closing",
    );
}

#[test]
fn another_persons_statement_reads_and_pays_as_a_missing_one() {
    let (server, clock) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    closed(&clock);
    let him = signed(&server, HIM).unwrap();
    let list = him.get(&format!("/cards/{CARD}/statements")).unwrap();
    refused(&list, StatusCode::NOT_FOUND, "not_found");
    let found = him.get(&statement_path("2026-02-10")).unwrap();
    refused(&found, StatusCode::NOT_FOUND, "not_found");
    let paid = him.pay("2026-02-10", payment(100, None, 1)).unwrap();
    refused(&paid, StatusCode::NOT_FOUND, "not_found");
}
