//! Expenses through the API, on SQLite, and the account balance they move.

use std::error::Error;

use axum::http::StatusCode;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
pub mod support;

use support::http::{Answer, Sent, send, send_if_match};
use support::server::{HER, HER_INTER, HIM, PASSWORD, Person, Server, refused, server};

type Outcome<T> = Result<T, Box<dyn Error>>;

const ACCOUNT: &str = "0198c0de-0000-7000-8000-0000000000a1";
const PLACE: &str = "0198c0de-0000-7000-8000-0000000000b1";
const TAG: &str = "0198c0de-0000-7000-8000-0000000000c1";
const EXPENSE: &str = "0198c0de-0000-7000-8000-0000000000e1";
const OTHER: &str = "0198c0de-0000-7000-8000-0000000000e2";

/// A signed-in person.
struct Signed<'server> {
    server: &'server Server,
    cookie: String,
    csrf: String,
}

fn signed(server: &Server, person: Person) -> Outcome<Signed<'_>> {
    server.register(person)?;
    let cookie = server.sign_in(person.email, PASSWORD)?.cookie();
    let csrf = server.csrf(&cookie)?;
    Ok(Signed {
        server,
        cookie,
        csrf,
    })
}

impl Signed<'_> {
    /// `asked` is a line such as `PUT /path`, and the version seen.
    fn change(&self, asked: (&str, u64), body: Value) -> Outcome<Answer> {
        let sent = Sent {
            line: asked.0.to_owned().leak(),
            body,
            cookie: self.cookie.clone(),
            csrf: self.csrf.clone(),
        };
        send_if_match(&self.server.app, sent, Some(asked.1))
    }

    fn send(&self, line: String, body: Value) -> Outcome<Answer> {
        let sent = Sent {
            line: line.leak(),
            body,
            cookie: self.cookie.clone(),
            csrf: self.csrf.clone(),
        };
        send(&self.server.app, sent)
    }

    fn get(&self, path: &str) -> Outcome<Answer> {
        self.send(format!("GET {path}"), Value::Null)
    }

    fn post(&self, path: &str, body: Value) -> Outcome<Answer> {
        self.send(format!("POST {path}"), body)
    }

    /// An account holding 100.00 since 2026-02-01, a place and a tag.
    fn furnished(&self) -> Outcome<()> {
        let account = json!({"id": ACCOUNT, "name": "Conta", "bankId": HER_INTER,
            "opening": {"balance": {"minorUnits": 10_000}, "date": "2026-02-01"}});
        self.post("/accounts", account)?;
        self.post("/places", json!({"id": PLACE, "name": "Feira"}))?;
        self.post("/tags", json!({"id": TAG, "name": "Casa"}))?;
        Ok(())
    }

    fn balance(&self) -> Outcome<Value> {
        let account = self.get(&format!("/accounts/{ACCOUNT}"))?;
        let balance = account.body.pointer("/balance/minorUnits");
        Ok(balance.cloned().unwrap_or_default())
    }
}

fn expense(minor_units: i64, date: &str) -> Value {
    json!({"id": EXPENSE, "value": {"minorUnits": minor_units}, "date": date,
        "paidFrom": {"type": "account", "accountId": ACCOUNT}, "placeId": PLACE, "tagIds": [TAG, TAG], "note": " pão ",
        "method": {"type": "boleto", "dueDate": "2026-02-10"}})
}

/// `value` with `field` replaced.
fn with(mut value: Value, field: &str, replacement: Value) -> Value {
    if let Some(object) = value.as_object_mut() {
        object.insert(field.to_owned(), replacement);
    }
    value
}

/// The body of an amendment to `minor_units`.
fn amendment(minor_units: i64) -> Value {
    let mut body = expense(minor_units, "2026-02-03");
    if let Some(object) = body.as_object_mut() {
        object.remove("id");
    }
    body
}

fn resource(minor_units: i64, date: &str, version: u64) -> Value {
    json!({"id": EXPENSE, "value": {"minorUnits": minor_units, "currency": "BRL"}, "date": date,
        "paidFrom": {"type": "account", "accountId": ACCOUNT}, "statementClosingDate": null, "statementMonth": null, "refunded": null, "refundable": null,
        "placeId": PLACE, "tagIds": [TAG], "note": "pão",
        "method": {"type": "boleto", "dueDate": "2026-02-10"},
        "voided": false, "version": version})
}

#[test]
fn the_balance_follows_register_and_amend() {
    let server = server(Registration::Open).unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    let new = expense(2_500, "2026-02-02");
    let made = her.post("/expenses", new).unwrap();
    assert_eq!(made.status, StatusCode::CREATED);
    assert_eq!(made.body, resource(2_500, "2026-02-02", 1));
    assert_eq!(her.balance().unwrap(), json!(7_500));
    let amend = format!("PUT /expenses/{EXPENSE}");
    let amended = her.change((&amend, 1), amendment(4_000)).unwrap();
    assert_eq!(amended.body, resource(4_000, "2026-02-03", 2));
    assert_eq!(her.balance().unwrap(), json!(6_000));
    let same = her.change((&amend, 2), amendment(4_000)).unwrap();
    assert_eq!(same.body, resource(4_000, "2026-02-03", 2));
}

/// The balance of the account and the expense as read back.
fn balance_and_read(her: &Signed<'_>) -> Outcome<[Value; 2]> {
    let read = her.get(&format!("/expenses/{EXPENSE}"))?;
    Ok([her.balance()?, read.body])
}

#[test]
fn voiding_restores_the_balance_and_keeps_the_expense() {
    let server = server(Registration::Open).unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    her.post("/expenses", expense(2_500, "2026-02-02")).unwrap();
    let void = format!("PUT /expenses/{EXPENSE}/voided");
    let voided = her.change((&void, 1), Value::Null).unwrap();
    let kept = with(resource(2_500, "2026-02-02", 2), "voided", json!(true));
    assert_eq!(voided.body, kept);
    assert_eq!(balance_and_read(&her).unwrap(), [json!(10_000), kept]);
}

#[test]
fn an_expense_before_the_opening_date_does_not_count() {
    let server = server(Registration::Open).unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    let made = her.post("/expenses", expense(100, "2026-01-31")).unwrap();
    assert_eq!(made.status, StatusCode::CREATED);
    assert_eq!(her.balance().unwrap(), json!(10_000));
}

/// The status and code of each refused registration.
fn refusals(her: &Signed<'_>) -> Outcome<Vec<(StatusCode, Value)>> {
    let good = with(expense(1, "2026-02-02"), "id", json!(OTHER));
    let bad = [
        ("value", json!({"minorUnits": 0})),
        ("value", json!({"minorUnits": 1, "currency": "USD"})),
        ("value", json!({"minorUnits": 1, "currency": "XXY"})),
        ("date", json!("2026-02-30")),
        ("note", json!("x".repeat(501))),
        ("paidFrom", json!({"type": "account", "accountId": OTHER})),
        ("placeId", json!(OTHER)),
        ("tagIds", json!([OTHER])),
        ("method", Value::Null),
        ("method", json!({"type": "pix", "dueDate": "2026-02-10"})),
        ("method", json!({"type": "boleto", "dueDate": "2026-02-30"})),
    ];
    let answers = bad.map(|(field, value)| her.post("/expenses", with(good.clone(), field, value)));
    answers
        .into_iter()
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
        (StatusCode::BAD_REQUEST, json!("invalid_request")),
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
