//! Credit cards through the API, on SQLite.

use std::error::Error;

use axum::http::{Method, StatusCode};
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
pub mod support;

use support::http::{Answer, ORIGIN, Sent, send};
use support::raw::{self, Raw};
use support::server::{HER, HIM, PASSWORD, Person, Server, refused, server};

type Outcome<T> = Result<T, Box<dyn Error>>;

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

    fn get(&self, path: &str) -> Outcome<Answer> {
        self.ask(format!("GET /cards{path}"), Value::Null)
    }

    fn register_card(&self, body: Value) -> Outcome<Answer> {
        self.ask("POST /cards".to_owned(), body)
    }

    fn act(&self, path: &str, body: Value) -> Outcome<Answer> {
        self.ask(format!("POST /cards/{path}"), body)
    }

    /// `act` stating the version in `If-Match`.
    fn matching(&self, path: &str, tag: &str, body: Value) -> Outcome<(StatusCode, Value)> {
        let request = Raw {
            line: (Method::POST, format!("/api/v1/cards/{path}").leak()),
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
        "issuer": "Nubank",
        "limit": {"minorUnits": 500_000},
        "closingDay": 3,
        "dueDay": 10,
    })
}

fn edited_values(version: u64) -> Value {
    json!({
        "name": "Black",
        "issuer": "Itau",
        "limit": brl(900_000),
        "closingDay": 31,
        "dueDay": 7,
        "version": version,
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
        "issuer": "Nubank",
        "limit": brl(500_000),
        "closingDay": 3,
        "dueDay": 10,
        "archived": false,
        "version": 1,
    })
}

fn edited_resource() -> Value {
    json!({
        "id": FIRST,
        "name": "Black",
        "issuer": "Itau",
        "limit": brl(900_000),
        "closingDay": 31,
        "dueDay": 7,
        "archived": false,
        "version": 2,
    })
}

fn header<'answer>(answer: &'answer Answer, name: &str) -> Option<&'answer str> {
    answer
        .headers
        .get(name)
        .and_then(|value| value.to_str().ok())
}

#[test]
fn a_person_registers_edits_archives_and_reads_a_card() {
    let server = server(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    let created = ana.register_card(registration(FIRST)).unwrap();
    assert_eq!(created.status, StatusCode::CREATED);
    let location = format!("/api/v1/cards/{FIRST}");
    assert_eq!(header(&created, "location"), Some(location.as_str()));
    assert_eq!(header(&created, "etag"), Some("\"1\""));
    assert_eq!(created.body, resource());
    let edit = format!("{FIRST}/edit");
    let edited = ana.act(&edit, edited_values(1)).unwrap();
    assert_eq!(edited.body, edited_resource());
    let same = ana.act(&edit, edited_values(2)).unwrap();
    assert_eq!(same.body, edited_resource());
    let body = json!({});
    let (status, archived) = ana
        .matching(&format!("{FIRST}/archive"), "\"2\"", body)
        .unwrap();
    assert_eq!(status, StatusCode::OK);
    let wanted = with(edited_resource(), "archived", json!(true));
    assert_eq!(archived, with(wanted, "version", json!(3)));
    assert_eq!(ana.get(&format!("/{FIRST}")).unwrap().body, archived);
}

#[test]
fn the_list_is_paged_newest_first_and_keeps_archived_cards() {
    let server = server(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.register_card(registration(FIRST)).unwrap();
    ana.register_card(registration(SECOND)).unwrap();
    ana.act(&format!("{FIRST}/archive"), json!({"version": 1}))
        .unwrap();
    let first = ana.get("?limit=1").unwrap();
    assert_eq!(first.body["items"][0]["id"], SECOND);
    assert_eq!(first.body["next"], SECOND);
    let rest = ana.get(&format!("?limit=1&cursor={SECOND}")).unwrap();
    assert_eq!(rest.body["items"][0]["archived"], true);
    assert_eq!(rest.body["next"], Value::Null);
}

/// An answer, the status and code it must have, and the field it must name.
type Refusals = Vec<(Answer, u16, &'static str, &'static str)>;

/// A registration of a second card with `field` replaced.
fn registration_with(field: &str, value: Value) -> Value {
    with(registration(SECOND), field, value)
}

fn refused_registrations(ana: &Signed<'_>) -> Outcome<Refusals> {
    let send = |field, value| ana.register_card(registration_with(field, value));
    let unknown = json!({"minorUnits": 1, "currency": "ZZZ"});
    Ok(vec![
        (
            ana.register_card(registration(FIRST))?,
            409,
            "already_exists",
            "id",
        ),
        (send("name", json!("  "))?, 422, "invalid_name", "name"),
        (send("issuer", json!(""))?, 422, "invalid_name", "issuer"),
        (
            send("limit", json!({"minorUnits": 0}))?,
            422,
            "invalid_amount",
            "limit",
        ),
        (send("limit", unknown)?, 422, "unknown_currency", "limit"),
        (
            send("closingDay", json!(0))?,
            422,
            "invalid_day",
            "closingDay",
        ),
        (send("dueDay", json!(32))?, 422, "invalid_day", "dueDay"),
        (send("id", json!("card"))?, 400, "invalid_request", "id"),
        (send("bank", json!("x"))?, 400, "invalid_request", ""),
    ])
}

fn refused_actions(ana: &Signed<'_>) -> Outcome<Refusals> {
    let edit = format!("{FIRST}/edit");
    let archive = format!("{FIRST}/archive");
    let dollars = json!({"minorUnits": 1, "currency": "USD"});
    let mismatch = ana.act(&edit, with(edited_values(1), "limit", dollars))?;
    let late = ana.act(&edit, with(edited_values(1), "dueDay", json!(32)))?;
    let stale = ana.act(&archive, json!({"version": 9}))?;
    let unversioned = ana.act(&archive, json!({}))?;
    ana.act(&archive, json!({"version": 1}))?;
    let closed = ana.act(&edit, edited_values(2))?;
    let again = ana.act(&archive, json!({"version": 2}))?;
    Ok(vec![
        (mismatch, 422, "currency_mismatch", "limit"),
        (late, 422, "invalid_day", "dueDay"),
        (stale, 409, "version_conflict", ""),
        (unversioned, 428, "precondition_required", ""),
        (closed, 422, "card_archived", ""),
        (again, 422, "card_archived", ""),
    ])
}

#[test]
fn a_refused_request_answers_a_stable_code_and_field() {
    let server = server(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.register_card(registration(FIRST)).unwrap();
    let refusals = [
        refused_registrations(&ana).unwrap(),
        refused_actions(&ana).unwrap(),
    ];
    for (answer, status, code, field) in refusals.into_iter().flatten() {
        refused(&answer, StatusCode::from_u16(status).unwrap(), code);
        let named = answer.body["params"]["field"].as_str().unwrap_or_default();
        assert_eq!(named, field, "{code}");
    }
}

#[test]
fn if_match_must_agree_with_the_body_and_be_current() {
    let server = server(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.register_card(registration(FIRST)).unwrap();
    let archive = format!("{FIRST}/archive");
    let both = json!({"version": 1});
    let (status, body) = ana.matching(&archive, "\"2\"", both).unwrap();
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    let (status, body) = ana.matching(&archive, "\"9\"", json!({})).unwrap();
    assert_eq!(status, StatusCode::PRECONDITION_FAILED, "{body}");
    assert_eq!(body["code"], "precondition_failed");
}

#[test]
fn another_person_cannot_see_or_change_a_card() {
    let server = server(Registration::Open).unwrap();
    let ana = signed(&server, HER).unwrap();
    let bia = signed(&server, HIM).unwrap();
    ana.register_card(registration(FIRST)).unwrap();
    let read = bia.get(&format!("/{FIRST}")).unwrap();
    refused(&read, StatusCode::NOT_FOUND, "not_found");
    let edit = bia.act(&format!("{FIRST}/edit"), edited_values(1)).unwrap();
    refused(&edit, StatusCode::NOT_FOUND, "not_found");
    let body = json!({"version": 1});
    let archived = bia.act(&format!("{FIRST}/archive"), body).unwrap();
    refused(&archived, StatusCode::NOT_FOUND, "not_found");
    assert_eq!(bia.get("").unwrap().body["items"], json!([]));
    assert_eq!(ana.get(&format!("/{FIRST}")).unwrap().body, resource());
}

#[test]
fn a_request_without_a_session_is_refused() {
    let server = server(Registration::Closed).unwrap();
    let sent = Sent {
        line: "GET /cards",
        body: Value::Null,
        cookie: String::new(),
        csrf: String::new(),
    };
    let answer = send(&server.app, sent).unwrap();
    refused(&answer, StatusCode::UNAUTHORIZED, "unauthenticated");
}
