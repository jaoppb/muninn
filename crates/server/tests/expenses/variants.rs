//! A field of another variant is refused by its path.

use axum::http::StatusCode;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

use super::support::server::{HER, refused, server};
use super::{ACCOUNT, OTHER, expense, signed, with};

/// A card that does not exist: the refusal comes first.
const CARD: &str = "0198c0de-0000-7000-8000-0000000000c1";

/// What an account paid with `extra` besides.
fn account_and(field: &str, extra: Value) -> Value {
    let paid = json!({"type": "account", "accountId": ACCOUNT, "method": {"type": "pix"}});
    with(paid, field, extra)
}

/// What a card paid with `extra` besides.
fn card_and(field: &str, extra: Value) -> Value {
    with(json!({"type": "credit_card", "cardId": CARD}), field, extra)
}

/// What paid, holding a field of another variant, and the path of that field.
fn misplaced() -> [(Value, &'static str); 5] {
    let dated = json!({"type": "pix", "dueDate": "2026-02-10"});
    [
        (account_and("cardId", json!(CARD)), "paidFrom.cardId"),
        (
            account_and("installments", json!({"count": 2})),
            "paidFrom.installments",
        ),
        (account_and("method", dated), "paidFrom.method.dueDate"),
        (card_and("accountId", json!(ACCOUNT)), "paidFrom.accountId"),
        (
            card_and("method", json!({"type": "pix"})),
            "paidFrom.method",
        ),
    ]
}

#[test]
fn a_field_of_another_variant_is_refused_by_its_path() {
    let server = server(Registration::Open).unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    for (paid, field) in misplaced() {
        let body = with(
            with(expense(1, "2026-02-02"), "id", json!(OTHER)),
            "paidFrom",
            paid,
        );
        let answer = her.post("/expenses", body).unwrap();
        refused(&answer, StatusCode::BAD_REQUEST, "field_not_accepted");
        assert_eq!(answer.body["params"]["field"], field);
    }
}

#[test]
fn an_income_refuses_a_due_date_on_a_method_that_has_none() {
    let server = server(Registration::Open).unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    let body = json!({"id": OTHER, "value": {"minorUnits": 1}, "date": "2026-02-02",
        "accountId": ACCOUNT, "sourceId": OTHER,
        "method": {"type": "ted", "dueDate": "2026-02-10"}});
    let answer = her.post("/incomes", body).unwrap();
    refused(&answer, StatusCode::BAD_REQUEST, "field_not_accepted");
    assert_eq!(answer.body["params"]["field"], "method.dueDate");
}
