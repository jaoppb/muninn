//! Transfers through the API, on SQLite: both balances follow and month totals do not change.

use std::error::Error;

use axum::http::StatusCode;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
pub mod support;

use support::http::{Answer, Sent, send, send_if_match};
use support::server::{HER, HER_INTER, HIM, PASSWORD, Person, Server, server};

type Outcome<T> = Result<T, Box<dyn Error>>;

const FIRST: &str = "0198c0de-0000-7000-8000-0000000000a1";
const SECOND: &str = "0198c0de-0000-7000-8000-0000000000a2";
const DOLLARS: &str = "0198c0de-0000-7000-8000-0000000000a3";
const TAG: &str = "0198c0de-0000-7000-8000-0000000000c1";
const MOVE: &str = "0198c0de-0000-7000-8000-0000000000d1";

/// A signed-in person.
struct Signed<'server> {
    server: &'server Server,
    cookie: String,
    csrf: String,
}

fn signed(server: &Server, person: Person) -> Outcome<Signed<'_>> {
    server.register(person)?;
    session(server, person)
}

fn session(server: &Server, person: Person) -> Outcome<Signed<'_>> {
    let cookie = server.sign_in(person.email, PASSWORD)?.cookie();
    let csrf = server.csrf(&cookie)?;
    Ok(Signed {
        server,
        cookie,
        csrf,
    })
}

impl Signed<'_> {
    fn send(&self, line: String, body: Value) -> Outcome<Answer> {
        let sent = Sent {
            line: line.leak(),
            body,
            cookie: self.cookie.clone(),
            csrf: self.csrf.clone(),
        };
        send(&self.server.app, sent)
    }

    fn get(&self, path: &str) -> Outcome<Value> {
        Ok(self.send(format!("GET {path}"), Value::Null)?.body)
    }

    /// Puts `body` at `path`, seen at `version`.
    fn put(&self, asked: (&str, u64), body: Value) -> Outcome<Answer> {
        let sent = Sent {
            line: format!("PUT {}", asked.0).leak(),
            body,
            cookie: self.cookie.clone(),
            csrf: self.csrf.clone(),
        };
        send_if_match(&self.server.app, sent, Some(asked.1))
    }

    fn post(&self, path: &str, body: Value) -> Outcome<Answer> {
        self.send(format!("POST {path}"), body)
    }

    fn open(&self, account: &str, currency: &str) -> Outcome<()> {
        let balance = json!({"minorUnits": 10_000, "currency": currency});
        let body = json!({"id": account, "name": currency, "bankId": HER_INTER,
            "opening": {"balance": balance, "date": "2026-02-10"}});
        let answer = self.post("/accounts", body)?;
        let opened = answer.status == StatusCode::CREATED;
        opened.then_some(()).ok_or_else(|| "not opened".into())
    }

    fn balance(&self, account: &str) -> Outcome<i64> {
        let found = self.get(&format!("/accounts/{account}"))?;
        let units = found.pointer("/balance/minorUnits");
        units
            .and_then(Value::as_i64)
            .ok_or_else(|| "no balance".into())
    }
}

fn moving(into: &str, minor_units: i64) -> Value {
    json!({"sourceAccountId": FIRST, "destinationAccountId": into,
        "value": {"minorUnits": minor_units, "currency": "BRL"}, "date": "2026-03-02"})
}

fn registering(into: &str, minor_units: i64) -> Value {
    let mut body = moving(into, minor_units);
    if let Some(fields) = body.as_object_mut() {
        fields.insert("id".to_owned(), json!(MOVE));
        fields.insert("tagIds".to_owned(), json!([TAG]));
        fields.insert("note".to_owned(), json!("Aluguel de março"));
    }
    body
}

fn code(answer: &Answer) -> &str {
    answer
        .body
        .get("code")
        .and_then(Value::as_str)
        .unwrap_or("")
}

fn furnished(person: &Signed<'_>) -> Outcome<()> {
    person.open(FIRST, "BRL")?;
    person.open(SECOND, "BRL")?;
    person.open(DOLLARS, "USD")?;
    person.post("/tags", json!({"id": TAG, "name": "Casa"}))?;
    Ok(())
}

fn ids(list: &Value) -> Vec<&str> {
    let items = list.get("items").and_then(Value::as_array);
    let items = items.into_iter().flatten();
    items
        .filter_map(|item| item.get("id").and_then(Value::as_str))
        .collect()
}

/// A server where she has her accounts and tag, and has moved 3.00 from the first to the second.
fn moved(registration: Registration) -> Outcome<Server> {
    let server = server(registration)?;
    let her = signed(&server, HER)?;
    furnished(&her)?;
    let made = her.post("/transfers", registering(SECOND, 300))?;
    let created = made.status == StatusCode::CREATED;
    created.then_some(()).ok_or_else(|| format!("{made:?}"))?;
    Ok(server)
}

/// The totals and the totals by tag of a month view.
fn totals(month: &Value) -> [Option<Value>; 2] {
    let section = month.pointer("/sections/0").cloned().unwrap_or_default();
    [
        section.get("totals").cloned(),
        section.get("byTag").cloned(),
    ]
}

#[test]
fn a_transfer_moves_both_balances_and_leaves_month_totals() {
    let server = server(Registration::Closed).unwrap();
    let her = signed(&server, HER).unwrap();
    furnished(&her).unwrap();
    let before = her.get("/months/2026-03").unwrap();
    her.post("/transfers", registering(SECOND, 300)).unwrap();
    let balances = [FIRST, SECOND].map(|account| her.balance(account).unwrap());
    assert_eq!(balances, [9_700, 10_300]);
    let after = her.get("/months/2026-03").unwrap();
    assert_eq!(totals(&after), totals(&before));
    assert_ne!(after, before);
}

#[test]
fn transfers_are_listed_by_account_tag_note_and_day() {
    let server = moved(Registration::Closed).unwrap();
    let her = session(&server, HER).unwrap();
    let path = format!("/transfers?accountId={SECOND}&tagId={TAG}&search=marco&from=2026-03-02");
    assert_eq!(ids(&her.get(&path).unwrap()), [MOVE]);
    let shortcut = her.get(&format!("/accounts/{SECOND}/transfers")).unwrap();
    assert_eq!(ids(&shortcut), [MOVE]);
    let former = her.get("/transfers?q=marco").unwrap();
    assert_eq!(former["params"]["field"], "q");
}

#[test]
fn an_amendment_moves_the_balances() {
    let server = moved(Registration::Closed).unwrap();
    let her = session(&server, HER).unwrap();
    let path = format!("/transfers/{MOVE}");
    let amended = her.put((&path, 1), moving(SECOND, 500)).unwrap();
    assert_eq!(amended.status, StatusCode::OK, "{amended:?}");
    assert_eq!(her.balance(SECOND).unwrap(), 10_500);
}

#[test]
fn a_voided_transfer_moves_nothing_and_takes_no_change() {
    let server = moved(Registration::Closed).unwrap();
    let her = session(&server, HER).unwrap();
    let path = format!("/transfers/{MOVE}/voided");
    let voided = her.put((&path, 1), Value::Null).unwrap();
    assert!(voided.body["voidedAt"].is_string(), "{}", voided.body);
    assert_eq!(her.balance(FIRST).unwrap(), 10_000);
    let again = her.put((&path, 2), Value::Null).unwrap();
    let refused = (again.status, code(&again));
    assert_eq!(refused, (StatusCode::CONFLICT, "transfer_voided"));
    let listed = her.get("/transfers?state=voided").unwrap();
    assert_eq!(ids(&listed), [MOVE]);
    let every = her.get("/transfers?state=all").unwrap();
    assert_eq!(ids(&every), [MOVE]);
}

#[test]
fn a_transfer_that_cannot_be_is_refused() {
    let server = server(Registration::Closed).unwrap();
    let her = signed(&server, HER).unwrap();
    furnished(&her).unwrap();
    let refused = |body: Value| {
        let answer = her.post("/transfers", body).unwrap();
        (answer.status, code(&answer).to_owned())
    };
    let unprocessable = StatusCode::UNPROCESSABLE_ENTITY;
    for (body, expected) in [
        (registering(FIRST, 1), "same_account"),
        (registering(DOLLARS, 1), "currency_mismatch"),
        (registering(SECOND, 0), "invalid_amount"),
    ] {
        assert_eq!(refused(body), (unprocessable, expected.to_owned()));
    }
    let mut unknown = registering(SECOND, 1);
    unknown["paymentMethod"] = json!("pix");
    assert_eq!(refused(unknown).0, StatusCode::BAD_REQUEST);
}

#[test]
fn another_person_cannot_read_or_change_a_transfer() {
    let server = server(Registration::Open).unwrap();
    let her = signed(&server, HER).unwrap();
    furnished(&her).unwrap();
    her.post("/transfers", registering(SECOND, 300)).unwrap();
    let him = signed(&server, HIM).unwrap();
    let path = format!("/transfers/{MOVE}");
    let found = him.send(format!("GET {path}"), Value::Null).unwrap();
    assert_eq!(found.status, StatusCode::NOT_FOUND);
    let voided = him
        .put((&format!("{path}/voided"), 1), Value::Null)
        .unwrap();
    assert_eq!(voided.status, StatusCode::NOT_FOUND);
    let listed = him
        .send(format!("GET /accounts/{FIRST}/transfers"), Value::Null)
        .unwrap();
    assert_eq!(listed.status, StatusCode::NOT_FOUND);
    assert_eq!(ids(&him.get("/transfers").unwrap()), [""; 0]);
    assert_eq!(her.balance(FIRST).unwrap(), 9_700);
}
