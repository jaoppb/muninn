//! The icon of credit cards through the API, on SQLite.

use std::error::Error;

use axum::http::StatusCode;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
pub mod support;

use support::http::{Answer, Sent, send, send_if_match};
use support::server::{HER, HER_INTER, PASSWORD, Server, refused, server};

type Outcome<T> = Result<T, Box<dyn Error>>;

const CARD: &str = "0198c0de-0000-7000-8000-0000000000c1";

struct Signed<'server> {
    server: &'server Server,
    cookie: String,
    csrf: String,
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

    fn register(&self, icon: &Value) -> Outcome<Answer> {
        let body = json!({
            "id": CARD,
            "name": "Roxinho",
            "issuer": {"bankId": HER_INTER},
            "limit": {"minorUnits": 100, "currency": "BRL"},
            "cycle": {"closingDay": 3, "dueDay": 10},
            "look": {"icon": icon},
        });
        self.send("POST /cards".to_owned(), body)
    }

    /// Puts `body` at `path` under the card, seen at `version`.
    fn put(&self, asked: (&str, u64), body: Value) -> Outcome<Answer> {
        let sent = Sent {
            line: format!("PUT /cards/{CARD}/{}", asked.0).leak(),
            body,
            cookie: self.cookie.clone(),
            csrf: self.csrf.clone(),
        };
        send_if_match(&self.server.app, sent, Some(asked.1))
    }

    fn change(&self, version: u64, body: Value) -> Outcome<Answer> {
        self.put(("icon", version), body)
    }

    fn read_icon(&self) -> Outcome<Value> {
        let answer = self.send(format!("GET /cards/{CARD}"), Value::Null)?;
        let found = answer.body.pointer("/look/icon").cloned();
        found.ok_or_else(|| "no icon field".into())
    }
}

fn signed(server: &Server) -> Outcome<Signed<'_>> {
    server.register(HER)?;
    let cookie = server.sign_in(HER.email, PASSWORD)?.cookie();
    let csrf = server.csrf(&cookie)?;
    Ok(Signed {
        server,
        cookie,
        csrf,
    })
}

/// The version, icon and read icon after asking for `icon` at `version`.
fn changed(her: &Signed<'_>, icon: &Value, version: u64) -> Outcome<[Value; 3]> {
    let answer = her.change(version, json!({"icon": icon}))?;
    let field = |path: &str| answer.body.pointer(path).cloned().unwrap_or_default();
    Ok([field("/version"), field("/look/icon"), her.read_icon()?])
}

#[test]
fn a_card_is_registered_with_its_icon_changes_it_and_clears_it() {
    let server = server(Registration::Closed).unwrap();
    let her = signed(&server).unwrap();
    let registered = her.register(&json!("wallet")).unwrap();
    assert_eq!(registered.status, StatusCode::CREATED);
    assert_eq!(her.read_icon().unwrap(), "wallet");
    let savings = json!("savings");
    let first = changed(&her, &savings, 1).unwrap();
    let same = changed(&her, &savings, 2).unwrap();
    let cleared = changed(&her, &Value::Null, 2).unwrap();
    assert_eq!(first, [json!(2), savings.clone(), savings]);
    assert_eq!(same, first);
    assert_eq!(cleared, [json!(3), Value::Null, Value::Null]);
}

#[test]
fn a_card_registered_without_an_icon_answers_null_and_an_archived_one_changes_it() {
    let server = server(Registration::Closed).unwrap();
    let her = signed(&server).unwrap();
    let registered = her.register(&Value::Null).unwrap();
    assert_eq!(registered.body.pointer("/look/icon"), Some(&Value::Null));
    her.put(("archived", 1), Value::Null).unwrap();
    let changed = her.change(2, json!({"icon": "vault"}));
    assert_eq!(
        changed.unwrap().body.pointer("/look/icon"),
        Some(&json!("vault"))
    );
}

#[test]
fn an_unknown_key_or_a_missing_field_is_refused() {
    let server = server(Registration::Closed).unwrap();
    let her = signed(&server).unwrap();
    let answer = her.register(&json!("landmark")).unwrap();
    refused(&answer, StatusCode::UNPROCESSABLE_ENTITY, "unknown_icon");
    assert_eq!(
        answer.body.pointer("/params/field"),
        Some(&json!("look.icon"))
    );
    her.register(&Value::Null).unwrap();
    let answer = her.change(1, json!({"icon": ""})).unwrap();
    refused(&answer, StatusCode::UNPROCESSABLE_ENTITY, "unknown_icon");
    let silent = her.change(1, json!({})).unwrap();
    refused(&silent, StatusCode::BAD_REQUEST, "invalid_request");
}

#[test]
fn an_edit_does_not_take_an_icon() {
    let server = server(Registration::Closed).unwrap();
    let her = signed(&server).unwrap();
    her.register(&json!("wallet")).unwrap();
    let body = json!({
        "name": "Black",
        "issuer": {"bankId": HER_INTER},
        "limit": {"minorUnits": 100, "currency": "BRL"},
        "cycle": {"closingDay": 3, "dueDay": 10},
        "look": {"icon": "star"},
    });
    let answer = her.put(("details", 1), body).unwrap();
    refused(&answer, StatusCode::BAD_REQUEST, "invalid_request");
}

const PLACE: &str = "0198c0de-0000-7000-8000-0000000000f1";
const EXPENSE: &str = "0198c0de-0000-7000-8000-0000000000e1";

/// A purchase of March on the card.
fn bought(her: &Signed<'_>) -> Outcome<()> {
    let place = json!({"id": PLACE, "name": "Padaria"});
    her.send("POST /places".to_owned(), place)?;
    let body = json!({
        "id": EXPENSE,
        "value": {"minorUnits": 50},
        "date": "2026-03-01",
        "paidFrom": {"type": "credit_card", "cardId": CARD},
        "placeId": PLACE,
    });
    let answer = her.send("POST /expenses".to_owned(), body)?;
    let created = answer.status == StatusCode::CREATED;
    Ok(created.then_some(()).ok_or_else(|| format!("{answer:?}"))?)
}

/// The card row at `path` of the March section, without its amounts.
fn row(month: &Value, path: &str) -> Vec<Value> {
    let found = month.pointer(&format!("/currencies/0/{path}/card"));
    let field = |path: &str| found.and_then(|card| card.pointer(path)).cloned();
    let fields = ["/id", "/name", "/look/icon", "/archivedAt"].into_iter();
    fields.filter_map(field).collect()
}

#[test]
fn the_card_rows_of_a_month_carry_the_label_of_the_card() {
    let server = server(Registration::Closed).unwrap();
    let her = signed(&server).unwrap();
    her.register(&json!("wallet")).unwrap();
    bought(&her).unwrap();
    let month = her.send("GET /months/2026-03".to_owned(), Value::Null);
    let month = month.unwrap().body;
    let label = [json!(CARD), json!("Roxinho"), json!("wallet"), Value::Null];
    assert_eq!(row(&month, "byCard/0"), label);
    assert_eq!(row(&month, "cardDue/cards/0"), label);
    assert_eq!(row(&month, "statementsDue/0"), label);
    let bank = json!({"id": HER_INTER, "name": "Inter", "look": {"icon": "brand-inter", "color": null}, "archivedAt": null});
    for path in ["byCard/0", "cardDue/cards/0", "statementsDue/0"] {
        let found = month.pointer(&format!("/currencies/0/{path}/card/bank"));
        assert_eq!(found, Some(&bank), "{path}");
    }
}
