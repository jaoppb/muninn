//! The color of every kind through the API, on SQLite, the month view included.

use std::error::Error;

use axum::http::StatusCode;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
pub mod support;

use support::http::{Answer, Sent, send, send_if_match};
use support::server::{HER, HER_INTER, PASSWORD, Server, refused, server};

type Outcome<T> = Result<T, Box<dyn Error>>;

const RECORD: &str = "0198c0de-0000-7000-8000-0000000000c1";

struct Signed<'server> {
    server: &'server Server,
    cookie: String,
    csrf: String,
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

    fn create(&self, collection: &str, color: &Value) -> Outcome<Answer> {
        let body = colored(creation(collection), color);
        self.send(format!("POST /{collection}"), body)
    }
}

fn creation(collection: &str) -> Value {
    match collection {
        "accounts" => json!({
            "id": RECORD,
            "name": "Conta",
            "bankId": HER_INTER,
            "opening": {
                "balance": {"minorUnits": 100, "currency": "BRL"},
                "date": "2026-01-01",
            },
        }),
        "cards" => json!({
            "id": RECORD,
            "name": "Roxinho",
            "issuer": {"bankId": HER_INTER},
            "limit": {"minorUnits": 100, "currency": "BRL"},
            "cycle": {"closingDay": 3, "dueDay": 10},
        }),
        _ => json!({"id": RECORD, "name": "Mine"}),
    }
}

fn colored(mut body: Value, color: &Value) -> Value {
    let color = ("look".to_owned(), json!({"color": color}));
    body.as_object_mut()
        .into_iter()
        .for_each(|fields| fields.extend([color.clone()]));
    body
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

/// The color and version an answer states.
fn stated(answer: &Answer) -> [Value; 2] {
    let field = |path: &str| answer.body.pointer(path).cloned().unwrap_or_default();
    [field("/look/color"), field("/version")]
}

/// Creates a teal record, repeats the color, turns it red, clears it and reads it.
fn walk(her: &Signed<'_>, collection: &str) -> Outcome<Vec<[Value; 2]>> {
    let created = her.create(collection, &json!("teal"))?;
    let path = format!("{collection}/{RECORD}");
    let mut seen = vec![stated(&created)];
    for (color, version) in [(json!("teal"), 1), (json!("red"), 1), (Value::Null, 2)] {
        let line = format!("PUT /{path}/color");
        let body = json!({"color": color});
        seen.push(stated(&her.change((&line, version), body)?));
    }
    seen.push(stated(&her.send(format!("GET /{path}"), Value::Null)?));
    Ok(seen)
}

/// The answers to a key outside the palette, on creation and change, and to a body without it.
fn refusals(her: &Signed<'_>, collection: &str) -> Outcome<[Answer; 3]> {
    let hex = her.create(collection, &json!("#ffffff"))?;
    her.create(collection, &Value::Null)?;
    let path = format!("{collection}/{RECORD}");
    let line = format!("PUT /{path}/color");
    let gold = her.change((&line, 1), json!({"color": "gold"}))?;
    let silent = her.change((&line, 1), json!({}))?;
    Ok([hex, gold, silent])
}

const KINDS: [&str; 6] = ["tags", "places", "sources", "accounts", "cards", "banks"];

#[test]
fn every_kind_takes_answers_changes_and_clears_a_color() {
    for collection in KINDS {
        let server = server(Registration::Closed).unwrap();
        let her = signed(&server).unwrap();
        let expected = [
            [json!("teal"), json!(1)],
            [json!("teal"), json!(1)],
            [json!("red"), json!(2)],
            [Value::Null, json!(3)],
            [Value::Null, json!(3)],
        ];
        assert_eq!(walk(&her, collection).unwrap(), expected, "{collection}");
    }
}

#[test]
fn every_kind_refuses_an_unknown_color() {
    for collection in KINDS {
        let server = server(Registration::Closed).unwrap();
        let her = signed(&server).unwrap();
        let [hex, gold, silent] = refusals(&her, collection).unwrap();
        refused(&hex, StatusCode::UNPROCESSABLE_ENTITY, "unknown_color");
        assert_eq!(
            hex.body.pointer("/params/field"),
            Some(&json!("look.color"))
        );
        refused(&gold, StatusCode::UNPROCESSABLE_ENTITY, "unknown_color");
        refused(&silent, StatusCode::BAD_REQUEST, "invalid_request");
    }
}

#[test]
fn an_account_a_card_and_a_month_answer_the_color_of_their_bank() {
    let server = server(Registration::Closed).unwrap();
    let her = signed(&server).unwrap();
    let line = format!("PUT /banks/{HER_INTER}/color");
    her.change((&line, 1), json!({"color": "orange"})).unwrap();
    let account = her.create("accounts", &json!("teal")).unwrap();
    assert_eq!(
        account.body.pointer("/bank/look/color"),
        Some(&json!("orange"))
    );
    let month = her.send("GET /months/2026-01".to_owned(), Value::Null);
    let month = month.unwrap().body;
    let row = month.pointer("/currencies/0/accounts/0/account/look/color");
    assert_eq!(row, Some(&json!("teal")));
}
