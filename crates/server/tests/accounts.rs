//! Bank accounts through the API, on SQLite.

use std::error::Error;

use axum::http::StatusCode;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
pub mod support;

use support::http::{Answer, Sent, send, send_if_match};
use support::server::{HER, HER_INTER, HIM, PASSWORD, Person, Server, WHEN, frozen, refused};

type Outcome<T> = Result<T, Box<dyn Error>>;

const FIRST: &str = "0198c0de-0000-7000-8000-0000000000b1";
const SECOND: &str = "0198c0de-0000-7000-8000-0000000000b2";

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
        self.ask(format!("GET /accounts{path}"), Value::Null)
    }

    fn open(&self, body: Value) -> Outcome<Answer> {
        self.ask("POST /accounts".to_owned(), body)
    }

    /// Changes `method_path`, such as `PUT {id}/name`, seen at `version`.
    fn act(&self, asked: (&str, u64), body: Value) -> Outcome<Answer> {
        let (method, path) = asked.0.split_once(' ').ok_or("no method")?;
        let sent = Sent {
            line: format!("{method} /accounts/{path}").leak(),
            body,
            cookie: self.cookie.clone(),
            csrf: self.csrf.clone(),
        };
        send_if_match(&self.server.app, sent, Some(asked.1))
    }
}

fn opening(account_id: &str) -> Value {
    json!({
        "id": account_id,
        "name": " Conta ",
        "bankId": HER_INTER,
        "opening": {"balance": {"minorUnits": -2500}, "date": "2026-01-31"},
    })
}

fn brl(minor_units: i64) -> Value {
    json!({"minorUnits": minor_units, "currency": "BRL"})
}

/// `value` with `field` replaced.
fn with(mut value: Value, field: &str, replacement: Value) -> Value {
    if let Some(object) = value.as_object_mut() {
        object.insert(field.to_owned(), replacement);
    }
    value
}

fn opened(balance: &Value) -> Value {
    json!({"balance": balance, "date": "2026-01-31"})
}

/// The first account as a resource, still open.
fn resource(version: u64, name: &str, balance: i64) -> Value {
    json!({
        "id": FIRST,
        "name": name,
        "bank": {"id": HER_INTER, "name": "Inter", "icon": "brand-inter", "color": null, "archivedAt": null},
        "icon": null,
        "color": null,
        "opening": opened(&brl(balance)),
        "balance": brl(balance),
        "archivedAt": null,
        "version": version,
    })
}

fn header<'answer>(answer: &'answer Answer, name: &str) -> Option<&'answer str> {
    answer
        .headers
        .get(name)
        .and_then(|value| value.to_str().ok())
}

fn renamed_corrected_and_archived(ana: &Signed<'_>) -> Outcome<[Value; 3]> {
    let name = format!("PUT {FIRST}/name");
    let renamed = ana.act((&name, 1), json!({"name": "Nova"}))?;
    let opening = format!("PUT {FIRST}/opening");
    let corrected = ana.act((&opening, 2), json!({"opening": opened(&brl(900))}))?;
    let archive = format!("PUT {FIRST}/archived");
    let archived = ana.act((&archive, 3), Value::Null)?;
    Ok([renamed.body, corrected.body, archived.body])
}

#[test]
fn a_person_opens_renames_corrects_archives_and_reads_an_account() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    let created = ana.open(opening(FIRST)).unwrap();
    assert_eq!(created.status, StatusCode::CREATED);
    let location = format!("/api/v1/accounts/{FIRST}");
    assert_eq!(header(&created, "location"), Some(location.as_str()));
    assert_eq!(header(&created, "etag"), Some("\"1\""));
    assert_eq!(created.body, resource(1, "Conta", -2500));
    let changed = renamed_corrected_and_archived(&ana).unwrap();
    let archived = with(resource(4, "Nova", 900), "archivedAt", json!(WHEN));
    let expected = [
        resource(2, "Nova", -2500),
        resource(3, "Nova", 900),
        archived.clone(),
    ];
    assert_eq!(changed, expected);
    assert_eq!(ana.get(&format!("/{FIRST}")).unwrap().body, archived);
}

#[test]
fn the_list_is_paged_newest_first_and_keeps_archived_accounts() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.open(opening(FIRST)).unwrap();
    ana.open(opening(SECOND)).unwrap();
    let archive = format!("PUT {FIRST}/archived");
    ana.act((&archive, 1), Value::Null).unwrap();
    let first = ana.get("?limit=1").unwrap();
    assert_eq!(first.body["items"][0]["id"], SECOND);
    assert_eq!(first.body["next"], SECOND);
    let rest = ana.get(&format!("?limit=1&cursor={SECOND}")).unwrap();
    assert_eq!(rest.body["items"][0]["archivedAt"], WHEN);
    assert_eq!(rest.body["next"], Value::Null);
}

type Refusals = Vec<(Answer, u16, &'static str)>;

/// An opening of a second account with `field` replaced.
fn opening_with(field: &str, value: Value) -> Value {
    with(opening(SECOND), field, value)
}

/// Openings refused by a rule, with the status and code of each.
fn refused_openings(ana: &Signed<'_>) -> Outcome<Refusals> {
    let unknown = json!({"minorUnits": 1, "currency": "ZZZ"});
    let blank = opening_with("name", json!("  "));
    let nowhere = opening_with("bankId", json!(FIRST));
    let currency = opening_with("opening", opened(&unknown));
    Ok(vec![
        (ana.open(opening(FIRST))?, 409, "already_exists"),
        (ana.open(blank)?, 422, "invalid_name"),
        (ana.open(nowhere)?, 422, "unknown_bank"),
        (ana.open(currency)?, 422, "unknown_currency"),
    ])
}

fn unreadable_openings(ana: &Signed<'_>) -> Outcome<Refusals> {
    let balance = json!({"minorUnits": 1});
    let date = json!({"balance": balance, "date": "31/01/2026"});
    let date = opening_with("opening", date);
    let bad_id = opening_with("id", json!("conta"));
    let extra = opening_with("balance", json!(1));
    Ok(vec![
        (ana.open(date)?, 400, "invalid_request"),
        (ana.open(bad_id)?, 400, "invalid_request"),
        (ana.open(extra)?, 400, "invalid_request"),
    ])
}

/// Actions refused while the account is open, then once it is archived.
fn refused_actions(ana: &Signed<'_>) -> Outcome<Refusals> {
    let correct = format!("PUT {FIRST}/opening");
    let archive = format!("PUT {FIRST}/archived");
    let dollars = json!({"minorUnits": 1, "currency": "USD"});
    let body = json!({"opening": opened(&dollars)});
    let mismatch = ana.act((&correct, 1), body)?;
    let stale = ana.act((&archive, 9), Value::Null)?;
    let unversioned = ana.ask(format!("PUT /accounts/{FIRST}/archived"), Value::Null)?;
    ana.act((&archive, 1), Value::Null)?;
    let name = format!("PUT {FIRST}/name");
    let renamed = ana.act((&name, 2), json!({"name": "x"}))?;
    let again = ana.act((&archive, 2), Value::Null)?;
    Ok(vec![
        (mismatch, 422, "currency_mismatch"),
        (stale, 412, "precondition_failed"),
        (unversioned, 428, "precondition_required"),
        (renamed, 422, "account_archived"),
        (again, 422, "account_archived"),
    ])
}

fn refused_reads(ana: &Signed<'_>) -> Outcome<Refusals> {
    Ok(vec![
        (ana.get("?limit=0")?, 400, "invalid_request"),
        (ana.get("?archived=true")?, 400, "invalid_request"),
        (ana.get("/not-an-id")?, 404, "not_found"),
    ])
}

#[test]
fn a_refused_request_answers_a_stable_code() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.open(opening(FIRST)).unwrap();
    let refusals = [
        refused_openings(&ana).unwrap(),
        unreadable_openings(&ana).unwrap(),
        refused_actions(&ana).unwrap(),
        refused_reads(&ana).unwrap(),
    ];
    for (answer, status, code) in refusals.into_iter().flatten() {
        refused(&answer, StatusCode::from_u16(status).unwrap(), code);
    }
}

#[test]
fn another_person_cannot_see_or_change_an_account() {
    let server = frozen(Registration::Open).unwrap();
    let ana = signed(&server, HER).unwrap();
    let bia = signed(&server, HIM).unwrap();
    ana.open(opening(FIRST)).unwrap();
    let read = bia.get(&format!("/{FIRST}")).unwrap();
    refused(&read, StatusCode::NOT_FOUND, "not_found");
    let archive = format!("PUT {FIRST}/archived");
    let archived = bia.act((&archive, 1), Value::Null).unwrap();
    refused(&archived, StatusCode::NOT_FOUND, "not_found");
    assert_eq!(bia.get("").unwrap().body["items"], json!([]));
    let kept = ana.get(&format!("/{FIRST}")).unwrap();
    assert_eq!(kept.body["archivedAt"], Value::Null);
}
