//! Credit cards through the API, on SQLite.

use std::error::Error;

use axum::http::{Method, StatusCode};
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
#[path = "../support/mod.rs"]
pub mod support;

mod refusals;

use support::http::{Answer, ORIGIN, Sent, send, send_if_match};
use support::raw::{self, Raw};
use support::server::{HER, HER_INTER, HIM, PASSWORD, Person, Server, WHEN, frozen, refused};

type Outcome<T> = Result<T, Box<dyn Error>>;

/// The Itaú that Ana gets from the known banks.
const HER_ITAU: &str = "d0114092-e513-5a6c-aaf3-11b4ef036c2c";

const FIRST: &str = "0198c0de-0000-7000-8000-0000000000c1";
const SECOND: &str = "0198c0de-0000-7000-8000-0000000000c2";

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
    /// Sends `line`, which may be built by the test.
    fn ask(&self, line: String, body: Value) -> Outcome<Answer> {
        let sent = Sent {
            line: line.leak(),
            body,
            cookie: self.cookie.clone(),
            csrf: self.csrf.clone(),
        };
        send(&self.server.app, sent)
    }

    /// Sends `line`, seen at `version`.
    fn seen(&self, asked: (String, u64), body: Value) -> Outcome<Answer> {
        let (line, version) = asked;
        let sent = Sent {
            line: line.leak(),
            body,
            cookie: self.cookie.clone(),
            csrf: self.csrf.clone(),
        };
        send_if_match(&self.server.app, sent, Some(version))
    }

    fn get(&self, path: &str) -> Outcome<Answer> {
        self.ask(format!("GET /cards{path}"), Value::Null)
    }

    fn register_card(&self, body: Value) -> Outcome<Answer> {
        self.ask("POST /cards".to_owned(), body)
    }

    /// Changes `asked.0`, such as `PUT {id}/details`, seen at the version `asked.1`.
    fn act(&self, asked: (&str, u64), body: Value) -> Outcome<Answer> {
        let (method, path) = asked.0.split_once(' ').ok_or("no method")?;
        self.seen((format!("{method} /cards/{path}"), asked.1), body)
    }

    /// `act` stating the version in `If-Match`.
    fn matching(&self, asked: (&str, &str), body: &Value) -> Outcome<(StatusCode, Value)> {
        let (path, tag) = asked;
        let request = Raw {
            line: (Method::PUT, format!("/api/v1/cards/{path}").leak()),
            headers: vec![
                ("content-type", "application/json".to_owned()),
                ("origin", ORIGIN.to_owned()),
                ("cookie", self.cookie.clone()),
                ("x-csrf-token", self.csrf.clone()),
                ("if-match", tag.to_owned()),
            ],
            body: body.to_string(),
            peer: "127.0.0.1:1000",
        };
        let answer = raw::answer(&self.server.app, request)?;
        Ok((answer.status, answer.body))
    }
}

fn brl(minor_units: i64) -> Value {
    json!({"minorUnits": minor_units, "currency": "BRL"})
}

fn registration(card_id: &str) -> Value {
    json!({
        "id": card_id,
        "name": " Roxinho ",
        "bankId": HER_INTER,
        "limit": {"minorUnits": 500_000},
        "closingDay": 3,
        "dueDay": 10,
    })
}

fn edited_values() -> Value {
    json!({
        "name": "Black",
        "bankId": HER_ITAU,
        "product": "the-one",
        "lastFour": "0042",
        "limit": brl(900_000),
        "closingDay": 31,
        "dueDay": 7,
    })
}

/// `value` with `field` replaced.
fn with(mut value: Value, field: &str, replacement: Value) -> Value {
    if let Some(object) = value.as_object_mut() {
        object.insert(field.to_owned(), replacement);
    }
    value
}

/// The first card as a resource, still open.
fn resource() -> Value {
    json!({
        "id": FIRST,
        "name": "Roxinho",
        "bank": {"id": HER_INTER, "name": "Inter", "icon": "brand-inter", "color": null, "archivedAt": null},
        "product": null,
        "lastFour": null,
        "icon": null,
        "color": null,
        "limit": brl(500_000),
        "availableLimit": brl(500_000),
        "closingDay": 3,
        "dueDay": 10,
        "installmentRefund": "credit",
        "archivedAt": null,
        "version": 1,
    })
}

fn edited_resource() -> Value {
    json!({
        "id": FIRST,
        "name": "Black",
        "bank": {"id": HER_ITAU, "name": "Itaú", "icon": "brand-itau", "color": null, "archivedAt": null},
        "product": {"key": "the-one", "name": "The One"},
        "lastFour": "0042",
        "icon": null,
        "color": null,
        "limit": brl(900_000),
        "availableLimit": brl(900_000),
        "closingDay": 31,
        "dueDay": 7,
        "installmentRefund": "credit",
        "archivedAt": null,
        "version": 2,
    })
}

fn header<'answer>(answer: &'answer Answer, name: &str) -> Option<&'answer str> {
    answer
        .headers
        .get(name)
        .and_then(|value| value.to_str().ok())
}

/// Edits the first card twice with the same values, then archives it by `If-Match`.
fn edited_twice_and_archived(ana: &Signed<'_>) -> Outcome<[Value; 3]> {
    let edit = format!("PUT {FIRST}/details");
    let edited = ana.act((&edit, 1), edited_values())?;
    let same = ana.act((&edit, 2), edited_values())?;
    let asked = format!("{FIRST}/archived");
    let (_, archived) = ana.matching((&asked, "\"2\""), &json!({}))?;
    Ok([edited.body, same.body, archived])
}

#[test]
fn a_person_registers_edits_archives_and_reads_a_card() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    let created = ana.register_card(registration(FIRST)).unwrap();
    assert_eq!(created.status, StatusCode::CREATED);
    let location = format!("/api/v1/cards/{FIRST}");
    assert_eq!(header(&created, "location"), Some(location.as_str()));
    assert_eq!(header(&created, "etag"), Some("\"1\""));
    assert_eq!(created.body, resource());
    let archived = with(edited_resource(), "archivedAt", json!(WHEN));
    let archived = with(archived, "version", json!(3));
    let expected = [edited_resource(), edited_resource(), archived.clone()];
    assert_eq!(edited_twice_and_archived(&ana).unwrap(), expected);
    assert_eq!(ana.get(&format!("/{FIRST}")).unwrap().body, archived);
}

#[test]
fn the_list_is_paged_newest_first_and_keeps_archived_cards() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.register_card(registration(FIRST)).unwrap();
    ana.register_card(registration(SECOND)).unwrap();
    let archive = format!("PUT {FIRST}/archived");
    ana.act((&archive, 1), Value::Null).unwrap();
    let first = ana.get("?limit=1").unwrap();
    assert_eq!(first.body["items"][0]["id"], SECOND);
    assert_eq!(first.body["next"], SECOND);
    let rest = ana.get(&format!("?limit=1&cursor={SECOND}")).unwrap();
    assert_eq!(rest.body["items"][0]["archivedAt"], WHEN);
    assert_eq!(rest.body["next"], Value::Null);
}

#[test]
fn another_person_cannot_see_or_change_a_card() {
    let server = frozen(Registration::Open).unwrap();
    let ana = signed(&server, HER).unwrap();
    let bia = signed(&server, HIM).unwrap();
    ana.register_card(registration(FIRST)).unwrap();
    let read = bia.get(&format!("/{FIRST}")).unwrap();
    refused(&read, StatusCode::NOT_FOUND, "not_found");
    let details = format!("PUT {FIRST}/details");
    let edit = bia.act((&details, 1), edited_values()).unwrap();
    refused(&edit, StatusCode::NOT_FOUND, "not_found");
    let archive = format!("PUT {FIRST}/archived");
    let archived = bia.act((&archive, 1), Value::Null).unwrap();
    refused(&archived, StatusCode::NOT_FOUND, "not_found");
    assert_eq!(bia.get("").unwrap().body["items"], json!([]));
    let theirs = bia.register_card(registration(SECOND)).unwrap();
    refused(&theirs, StatusCode::UNPROCESSABLE_ENTITY, "unknown_bank");
    assert_eq!(ana.get(&format!("/{FIRST}")).unwrap().body, resource());
}

#[test]
fn a_request_without_a_session_is_refused() {
    let server = frozen(Registration::Closed).unwrap();
    let sent = Sent {
        line: "GET /cards",
        body: Value::Null,
        cookie: String::new(),
        csrf: String::new(),
    };
    let answer = send(&server.app, sent).unwrap();
    refused(&answer, StatusCode::UNAUTHORIZED, "unauthenticated");
}
