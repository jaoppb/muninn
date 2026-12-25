//! Carrying, voiding, changing the due date, and what is refused.

use axum::http::StatusCode;
use serde_json::{Value, json};

use super::support::server::{HER, HIM, refused};
use super::{CARD, EXPENSE, PAYMENT, closed, payment, signed, statement_path, world};

#[test]
fn a_carry_is_a_line_on_the_next_statement_until_the_payment_is_voided() {
    let (server, clock) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    closed(&clock);
    let paid = her
        .pay(("2026-02-10", 1), payment(5_000, Some(5_100)))
        .unwrap();
    assert_eq!(paid.body["status"], "paid", "{:?}", paid.body);
    assert_eq!(paid.body["payments"][0]["carried"]["minorUnits"], 5_100);
    let next = statement_path("2026-03-10");
    assert_eq!(her.value(&next, "/carried/line/minorUnits").unwrap(), 5_100);
    let payment_path = format!("{}/payments/{PAYMENT}", statement_path("2026-02-10"));
    let void = format!("PUT {payment_path}/voided");
    let undone = her.change((&void, 2), Value::Null).unwrap();
    assert_eq!(undone.body["status"], "closed", "{:?}", undone.body);
    assert_eq!(her.value(&next, "/carried/line/minorUnits").unwrap(), 0);
    let again = her.change((&void, 3), Value::Null).unwrap();
    refused(&again, StatusCode::CONFLICT, "payment_voided");
}

/// The values of a month's first section at each of the pointers.
fn read<const N: usize>(section: &Value, paths: [&str; N]) -> [Value; N] {
    paths.map(|path| section.pointer(path).cloned().unwrap_or_default())
}

fn assert_spent(section: &Value) {
    // 98.00 bought, and 3.00 that 48.00 cost to carry as 51.00.
    let paths = [
        "/totals/expenses/minorUnits",
        "/byTag/tags/0/tag/name",
        "/byTag/tags/0/totals/expenses/minorUnits",
        "/byCard/0/amount/minorUnits",
        "/byMethod/0/method",
    ];
    let expected = [
        json!(10_100),
        json!("Juros"),
        json!(300),
        json!(10_100),
        json!("credit_card"),
    ];
    assert_eq!(read(section, paths), expected);
}

fn assert_left_and_due(section: &Value) {
    let paths = [
        "/leftAccounts/total/minorUnits",
        "/leftAccounts/byCard/0/amount/minorUnits",
        "/statementsDue/0/period/closingDate",
        "/statementsDue/0/status",
    ];
    let expected = [
        json!(5_000),
        json!(5_000),
        json!("2026-02-10"),
        json!("paid"),
    ];
    assert_eq!(read(section, paths), expected);
}

#[test]
fn carried_interest_is_spent_in_the_month_of_the_payment_under_the_interest_tag() {
    let (server, clock) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    closed(&clock);
    let carried = payment(5_000, Some(5_100));
    her.pay(("2026-02-10", 1), carried).unwrap();
    let month = her.get("/months/2026-02").unwrap().body;
    let section = &month["currencies"][0];
    assert_spent(section);
    assert_left_and_due(section);
}

#[test]
fn a_payment_outside_the_rules_names_what_is_wrong() {
    let (server, clock) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    let early = her.pay(("2026-03-10", 1), payment(100, None)).unwrap();
    refused(&early, StatusCode::UNPROCESSABLE_ENTITY, "statement_open");
    closed(&clock);
    let unprocessable = StatusCode::UNPROCESSABLE_ENTITY;
    let over = her.pay(("2026-02-10", 1), payment(9_801, None)).unwrap();
    refused(&over, unprocessable, "payment_exceeds_outstanding");
    let low = her
        .pay(("2026-02-10", 1), payment(5_000, Some(4_799)))
        .unwrap();
    refused(&low, unprocessable, "carry_below_remainder");
    let mut before = payment(100, None);
    before["date"] = json!("2026-01-09");
    let before = her.pay(("2026-02-10", 1), before).unwrap();
    refused(&before, unprocessable, "payment_date_outside_statement");
    let mut stranger = payment(100, None);
    stranger["accountId"] = json!(EXPENSE);
    let stranger = her.pay(("2026-02-10", 1), stranger).unwrap();
    refused(&stranger, unprocessable, "unknown_account");
    let stale = her.pay(("2026-02-10", 7), payment(100, None)).unwrap();
    let changed = StatusCode::PRECONDITION_FAILED;
    refused(&stale, changed, "precondition_failed");
}

#[test]
fn a_due_date_is_changed_for_one_statement() {
    let (server, _) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    let none = her.get(&statement_path("2026-02-11")).unwrap();
    refused(&none, StatusCode::NOT_FOUND, "not_found");
    let change = format!("PUT {}/due-date", statement_path("2026-02-10"));
    let body = json!({"dueDate": "2026-02-21"});
    let changed = her.change((&change, 1), body).unwrap();
    assert_eq!(changed.body["dueDate"], "2026-02-21", "{:?}", changed.body);
    let body = json!({"dueDate": "2026-02-09"});
    let early = her.change((&change, 2), body).unwrap();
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
    let paid = him.pay(("2026-02-10", 1), payment(100, None)).unwrap();
    refused(&paid, StatusCode::NOT_FOUND, "not_found");
}
