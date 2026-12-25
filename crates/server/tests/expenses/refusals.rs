//! What is refused, with its code, and whose an expense is.

use axum::http::StatusCode;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

use super::support::server::{HER, HIM, refused, server};
use super::{ACCOUNT, EXPENSE, OTHER, Outcome, Signed, amendment, expense, signed, with};

/// The account of the expense, paying by `method`.
fn paid(method: &Value) -> Value {
    json!({"type": "account", "accountId": ACCOUNT, "method": method})
}

fn pix(account: &str) -> Value {
    json!({"type": "account", "accountId": account, "method": {"type": "pix"}})
}

/// The fields of an expense that cannot be.
fn bad_values() -> [(&'static str, Value); 8] {
    [
        ("value", json!({"minorUnits": 0})),
        ("value", json!({"minorUnits": 1, "currency": "USD"})),
        ("value", json!({"minorUnits": 1, "currency": "XXY"})),
        ("date", json!("2026-02-30")),
        ("note", json!("x".repeat(501))),
        ("paidFrom", pix(OTHER)),
        ("placeId", json!(OTHER)),
        ("tagIds", json!([OTHER])),
    ]
}

/// The payments by an account that cannot be.
fn bad_payers() -> [(&'static str, Value); 3] {
    [
        ("paidFrom", paid(&Value::Null)),
        (
            "paidFrom",
            paid(&json!({"type": "pix", "dueDate": "2026-02-10"})),
        ),
        (
            "paidFrom",
            paid(&json!({"type": "boleto", "dueDate": "2026-02-30"})),
        ),
    ]
}

/// The status and code of each refused registration.
fn refusals(her: &Signed<'_>) -> Outcome<Vec<(StatusCode, Value)>> {
    let good = with(expense(1, "2026-02-02"), "id", json!(OTHER));
    let bad = bad_values().into_iter().chain(bad_payers());
    let answers = bad.map(|(field, value)| her.post("/expenses", with(good.clone(), field, value)));
    answers
        .map(|answer| {
            let answer = answer?;
            let code = answer.body.get("code").cloned().unwrap_or_default();
            Ok((answer.status, code))
        })
        .collect()
}

#[test]
fn a_registration_that_cannot_be_is_refused() {
    let server = server(Registration::Open).unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    let unprocessable = |code: &str| (StatusCode::UNPROCESSABLE_ENTITY, json!(code));
    let expected = [
        unprocessable("invalid_amount"),
        unprocessable("currency_mismatch"),
        unprocessable("unknown_currency"),
        (StatusCode::BAD_REQUEST, json!("invalid_request")),
        unprocessable("invalid_note"),
        unprocessable("unknown_account"),
        unprocessable("unknown_place"),
        unprocessable("unknown_tag"),
        (StatusCode::BAD_REQUEST, json!("invalid_request")),
        (StatusCode::BAD_REQUEST, json!("field_not_accepted")),
        (StatusCode::BAD_REQUEST, json!("invalid_request")),
    ];
    assert_eq!(refusals(&her).unwrap(), expected);
    let extra = with(expense(1, "2026-02-02"), "colour", json!("red"));
    let extra = her.post("/expenses", extra).unwrap();
    refused(&extra, StatusCode::BAD_REQUEST, "invalid_request");
    assert_eq!(her.balance().unwrap(), json!(10_000));
}

#[test]
fn an_action_states_a_version_that_still_holds() {
    let server = server(Registration::Open).unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    her.post("/expenses", expense(1, "2026-02-02")).unwrap();
    let again = her.post("/expenses", expense(1, "2026-02-02")).unwrap();
    refused(&again, StatusCode::CONFLICT, "already_exists");
    let void = format!("PUT /expenses/{EXPENSE}/voided");
    let line = format!("PUT /expenses/{EXPENSE}/voided");
    let unstated = her.send(line, Value::Null).unwrap();
    refused(
        &unstated,
        StatusCode::PRECONDITION_REQUIRED,
        "precondition_required",
    );
    let stale = her.change((&void, 9), Value::Null).unwrap();
    refused(
        &stale,
        StatusCode::PRECONDITION_FAILED,
        "precondition_failed",
    );
    her.change((&void, 1), Value::Null).unwrap();
    let twice = her.change((&void, 2), Value::Null).unwrap();
    refused(&twice, StatusCode::CONFLICT, "entry_voided");
}

#[test]
fn another_persons_expense_is_not_found() {
    let server = server(Registration::Open).unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    her.post("/expenses", expense(1, "2026-02-02")).unwrap();
    let him = signed(&server, HIM).unwrap();
    let path = format!("/expenses/{EXPENSE}");
    let read = him.get(&path).unwrap();
    refused(&read, StatusCode::NOT_FOUND, "not_found");
    let line = format!("PUT {path}");
    let amended = him.change((&line, 1), amendment(2)).unwrap();
    refused(&amended, StatusCode::NOT_FOUND, "not_found");
    let line = format!("PUT {path}/voided");
    let voided = him.change((&line, 1), Value::Null).unwrap();
    refused(&voided, StatusCode::NOT_FOUND, "not_found");
    let spent = with(expense(1, "2026-02-02"), "id", json!(OTHER));
    let spent = him.post("/expenses", spent).unwrap();
    refused(&spent, StatusCode::UNPROCESSABLE_ENTITY, "unknown_account");
    assert_eq!(her.balance().unwrap(), json!(9_999));
}
