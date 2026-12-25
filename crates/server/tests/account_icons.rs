//! The icon of bank accounts through the API, on SQLite, the month view included.

use std::error::Error;

use axum::http::StatusCode;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
pub mod support;

use support::http::{Answer, Sent, send, send_if_match};
use support::server::{HER, HER_INTER, PASSWORD, Server, refused, server};

type Outcome<T> = Result<T, Box<dyn Error>>;

const ACCOUNT: &str = "0198c0de-0000-7000-8000-0000000000d1";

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

    fn open(&self, icon: &Value) -> Outcome<Answer> {
        let body = json!({
            "id": ACCOUNT,
            "name": "Conta",
            "bankId": HER_INTER,
            "opening": {
                "balance": {"minorUnits": 100, "currency": "BRL"},
                "date": "2026-01-01",
            },
            "look": {"icon": icon},
        });
        self.send("POST /accounts".to_owned(), body)
    }

    /// Puts `body` at the icon of the account, seen at `version`.
    fn change(&self, version: u64, body: Value) -> Outcome<Answer> {
        let sent = Sent {
            line: format!("PUT /accounts/{ACCOUNT}/icon").leak(),
            body,
            cookie: self.cookie.clone(),
            csrf: self.csrf.clone(),
        };
        send_if_match(&self.server.app, sent, Some(version))
    }

    fn month_icon(&self) -> Outcome<Value> {
        let answer = self.send("GET /months/2026-01".to_owned(), Value::Null)?;
        let found = answer
            .body
            .pointer("/currencies/0/accounts/0/account/look/icon");
        found.cloned().ok_or_else(|| "no account icon".into())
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

/// The version, icon and month icon after asking for `icon` at `version`.
fn changed(her: &Signed<'_>, icon: &Value, version: u64) -> Outcome<[Value; 3]> {
    let answer = her.change(version, json!({"icon": icon}))?;
    let field = |path: &str| answer.body.pointer(path).cloned().unwrap_or_default();
    Ok([field("/version"), field("/look/icon"), her.month_icon()?])
}

#[test]
fn an_account_is_opened_with_its_icon_changes_it_and_clears_it() {
    let server = server(Registration::Closed).unwrap();
    let her = signed(&server).unwrap();
    let opened = her.open(&json!("wallet")).unwrap();
    assert_eq!(opened.status, StatusCode::CREATED);
    assert_eq!(her.month_icon().unwrap(), "wallet");
    let savings = json!("savings");
    let first = changed(&her, &savings, 1).unwrap();
    let same = changed(&her, &savings, 2).unwrap();
    let cleared = changed(&her, &Value::Null, 2).unwrap();
    assert_eq!(first, [json!(2), savings.clone(), savings]);
    assert_eq!(same, first);
    assert_eq!(cleared, [json!(3), Value::Null, Value::Null]);
}

#[test]
fn an_account_opened_without_an_icon_answers_null_and_an_archived_one_changes_it() {
    let server = server(Registration::Closed).unwrap();
    let her = signed(&server).unwrap();
    let opened = her.open(&Value::Null).unwrap();
    assert_eq!(opened.body.pointer("/look/icon"), Some(&Value::Null));
    let line = format!("PUT /accounts/{ACCOUNT}/archived");
    let archive = Sent {
        line: line.leak(),
        body: Value::Null,
        cookie: her.cookie.clone(),
        csrf: her.csrf.clone(),
    };
    send_if_match(&her.server.app, archive, Some(1)).unwrap();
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
    let answer = her.open(&json!("landmark")).unwrap();
    refused(&answer, StatusCode::UNPROCESSABLE_ENTITY, "unknown_icon");
    assert_eq!(
        answer.body.pointer("/params/field"),
        Some(&json!("look.icon"))
    );
    her.open(&Value::Null).unwrap();
    let answer = her.change(1, json!({"icon": ""})).unwrap();
    refused(&answer, StatusCode::UNPROCESSABLE_ENTITY, "unknown_icon");
    let silent = her.change(1, json!({})).unwrap();
    refused(&silent, StatusCode::BAD_REQUEST, "invalid_request");
}

#[test]
fn an_opening_with_an_unknown_field_is_refused() {
    let server = server(Registration::Closed).unwrap();
    let her = signed(&server).unwrap();
    let body = json!({
        "id": ACCOUNT,
        "name": "Conta",
        "bankId": HER_INTER,
        "opening": {"balance": {"minorUnits": 1, "currency": "BRL"}, "date": "2026-01-01"},
        "colour": "red",
    });
    let answer = her.send("POST /accounts".to_owned(), body).unwrap();
    refused(&answer, StatusCode::BAD_REQUEST, "invalid_request");
}
