//! How an income was paid, which it need not say.

use axum::http::StatusCode;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

use super::support::server::{HER, refused, server};
use super::{INCOME, Outcome, Signed, amendment, expense_with_the_same_id, income, signed, with};

/// `value` without `field`.
fn without(mut value: Value, field: &str) -> Value {
    if let Some(object) = value.as_object_mut() {
        object.remove(field);
    }
    value
}

#[test]
fn an_income_is_registered_and_amended_without_a_method() {
    let server = server(Registration::Open).unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    let unstated = without(income(2_500, "2026-02-02"), "method");
    let made = her.post("/incomes", unstated).unwrap();
    assert_eq!(made.status, StatusCode::CREATED);
    assert_eq!(made.body["method"], Value::Null);
    let amend = format!("PUT /incomes/{INCOME}");
    let stated = her.change((&amend, 1), amendment(2_500)).unwrap();
    assert_eq!(stated.body["method"], json!({"type": "ted"}));
    let cleared = with(amendment(2_500), "method", Value::Null);
    let cleared = her.change((&amend, 2), cleared).unwrap();
    assert_eq!(cleared.body["method"], Value::Null);
    let omitted = without(amendment(3_000), "method");
    let omitted = her.change((&amend, 3), omitted).unwrap();
    assert_eq!(omitted.body["method"], Value::Null);
    assert_eq!(her.balance().unwrap(), json!(13_000));
}

/// How many incomes the list holds for `method`.
fn listed_by(her: &Signed<'_>, method: &str) -> Outcome<usize> {
    let listed = her.get(&format!("/entries?method={method}"))?;
    let items = listed.body.get("items").and_then(Value::as_array);
    Ok(items.ok_or("no items")?.len())
}

#[test]
fn an_income_paid_through_payroll_is_listed_by_its_method() {
    let server = server(Registration::Open).unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    let paid = json!({"type": "payroll"});
    let made = her.post("/incomes", with(income(1, "2026-02-02"), "method", paid));
    assert_eq!(made.unwrap().body["method"], json!({"type": "payroll"}));
    assert_eq!(listed_by(&her, "payroll").unwrap(), 1);
    assert_eq!(listed_by(&her, "none").unwrap(), 0);
}

#[test]
fn an_expense_still_needs_a_method_and_never_takes_payroll() {
    let server = server(Registration::Open).unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    let mut spent = expense_with_the_same_id(1_000);
    spent["paidFrom"]["method"] = json!({"type": "payroll"});
    let refusal = her.post("/expenses", spent.clone()).unwrap();
    refused(
        &refusal,
        StatusCode::UNPROCESSABLE_ENTITY,
        "method_not_accepted",
    );
    spent["paidFrom"] = without(spent["paidFrom"].clone(), "method");
    let missing = her.post("/expenses", spent).unwrap();
    refused(&missing, StatusCode::BAD_REQUEST, "invalid_request");
}
