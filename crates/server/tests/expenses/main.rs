//! Expenses through the API, on SQLite, and the account balance they move.

use std::error::Error;

use axum::http::StatusCode;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
mod refusals;
#[cfg(test)]
#[path = "../support/mod.rs"]
pub mod support;

use support::http::{Answer, Sent, send, send_if_match};
use support::server::{HER, HER_INTER, PASSWORD, Person, Server, server};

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
        "voidedAt": null, "version": version})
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
    let at = voided.body["voidedAt"].clone();
    assert!(at.is_string(), "{}", voided.body);
    let kept = with(resource(2_500, "2026-02-02", 2), "voidedAt", at);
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
