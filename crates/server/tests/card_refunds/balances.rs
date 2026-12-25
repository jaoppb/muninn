//! `refunded` and `refundable` on every answer of an expense.

use axum::http::StatusCode;
use serde_json::{Value, json};

use super::support::server::{HER, HER_INTER};
use super::{EXPENSE, Outcome, PLACE, REFUND, Signed, field, refund, signed, world};

/// What an answer about an expense says of its refunds.
fn balance(found: &Value) -> Value {
    json!([
        field(found, "/refunded/minorUnits"),
        field(found, "/refundable/minorUnits")
    ])
}

/// The balances the expense, the entries list and the open statement answer.
fn balances(her: &Signed<'_>) -> Outcome<[Value; 3]> {
    let single = her.get(&format!("/expenses/{EXPENSE}"))?;
    let listed = her.get("/entries")?;
    let lined = her.statement("2026-02-10")?;
    Ok([
        balance(&single),
        balance(&field(&listed, "/items/0")),
        balance(&field(&lined, "/purchases/0")),
    ])
}

/// The same balance from each of them.
fn everywhere(refunded: i64, left: i64) -> [Value; 3] {
    let found = json!([refunded, left]);
    [found.clone(), found.clone(), found]
}

#[test]
fn every_answer_of_a_card_purchase_holds_what_was_refunded_and_what_is_left() {
    let (server, _) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.bought().unwrap();
    assert_eq!(balances(&her).unwrap(), everywhere(0, 900));
    her.post("/refunds", refund(500, None)).unwrap();
    assert_eq!(balances(&her).unwrap(), everywhere(500, 400));
    let amend = json!({"value": {"minorUnits": 200}, "date": "2026-02-05", "version": 1});
    let path = format!("/refunds/{REFUND}/amend");
    her.post(&path, amend).unwrap();
    assert_eq!(balances(&her).unwrap(), everywhere(200, 700));
    let void = format!("/refunds/{REFUND}/void");
    her.post(&void, json!({"version": 2})).unwrap();
    assert_eq!(balances(&her).unwrap(), everywhere(0, 900));
    let void = format!("/expenses/{EXPENSE}/void");
    let voided = her.post(&void, json!({"version": 1})).unwrap();
    assert_eq!(balance(&voided.body), json!([0, 0]), "{:?}", voided.body);
}

#[test]
fn an_account_expense_answers_neither_sum() {
    let (server, _) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.bought().unwrap();
    let account = "0198c0de-0000-7000-8000-0000000000a1";
    let opened = json!({"id": account, "name": "Conta", "bankId": HER_INTER,
        "opening": {"balance": {"minorUnits": 1_000}, "date": "2026-01-01"}});
    her.post("/accounts", opened).unwrap();
    let expense = json!({"id": "0198c0de-0000-7000-8000-0000000000e2",
        "value": {"minorUnits": 100}, "date": "2026-02-04",
        "paidFrom": {"type": "account", "accountId": account},
        "placeId": PLACE, "method": {"type": "pix"}});
    let made = her.post("/expenses", expense).unwrap();
    assert_eq!(made.status, StatusCode::CREATED, "{:?}", made.body);
    let body = made.body.as_object().unwrap();
    assert_eq!(body.get("refunded"), Some(&Value::Null));
    assert_eq!(body.get("refundable"), Some(&Value::Null));
}
