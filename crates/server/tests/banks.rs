//! Banks through the API, on SQLite.

use std::error::Error;

use axum::http::StatusCode;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
pub mod support;

use support::http::{Answer, Sent, send_if_match};
use support::server::{HER, HIM, PASSWORD, Person, Server, WHEN, frozen, refused};

type Outcome<T> = Result<T, Box<dyn Error>>;

const MINE: &str = "0198c0de-0000-7000-8000-0000000000b1";
const OTHER: &str = "0198c0de-0000-7000-8000-0000000000b2";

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
        self.seen((line, None), body)
    }

    fn seen(&self, asked: (String, Option<u64>), body: Value) -> Outcome<Answer> {
        let (line, version) = asked;
        let sent = Sent {
            line: line.leak(),
            body,
            cookie: self.cookie.clone(),
            csrf: self.csrf.clone(),
        };
        send_if_match(&self.server.app, sent, version)
    }

    fn get(&self, path: &str) -> Outcome<Answer> {
        self.ask(format!("GET /banks{path}"), Value::Null)
    }

    fn create(&self, body: Value) -> Outcome<Answer> {
        self.ask("POST /banks".to_owned(), body)
    }

    /// Changes `method_path`, such as `PUT {id}/name`, seen at `version`.
    fn act(&self, asked: (&str, u64), body: Value) -> Outcome<Answer> {
        let (method_path, version) = asked;
        let (method, path) = method_path.split_once(' ').ok_or("no method")?;
        self.seen((format!("{method} /banks/{path}"), Some(version)), body)
    }

    /// The bank called `name` in the whole list.
    fn named(&self, name: &str) -> Outcome<Value> {
        let listed = self.get("?limit=100")?;
        let items = listed.body.get("items").and_then(Value::as_array);
        let items = items.ok_or("no items")?;
        let found = items.iter().find(|bank| bank["name"] == name);
        found.cloned().ok_or_else(|| "no such bank".into())
    }
}

#[test]
fn a_person_sees_the_known_banks_with_their_icons_and_products() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    let listed = ana.get("?limit=100").unwrap();
    assert_eq!(listed.status, StatusCode::OK, "{}", listed.body);
    assert_eq!(listed.body["items"].as_array().unwrap().len(), 20);
    assert_eq!(listed.body["next"], Value::Null);
}

#[test]
fn a_known_bank_answers_its_icon_key_and_products() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    let nubank = ana.named("Nubank").unwrap();
    assert_eq!(nubank["look"]["icon"], "brand-nubank");
    assert_eq!(nubank["known"], "nubank");
    assert_eq!(nubank["archivedAt"], Value::Null);
    assert_eq!(nubank["version"], 1);
    let product = json!({"key": "ultravioleta", "name": "Ultravioleta"});
    assert_eq!(nubank["products"][2], product);
}

#[test]
fn a_known_bank_without_card_products_answers_none() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    let wise = ana.named("Wise").unwrap();
    assert_eq!(
        (&wise["look"]["icon"], &wise["products"]),
        (&json!("brand-wise"), &json!([]))
    );
}

#[test]
fn a_bank_is_created_searched_and_paged() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    let made = ana
        .create(json!({"id": MINE, "name": "Banco da Vila"}))
        .unwrap();
    assert_eq!(made.status, StatusCode::CREATED, "{}", made.body);
    assert_eq!(made.headers["location"], format!("/api/v1/banks/{MINE}"));
    assert_eq!(made.body["known"], Value::Null);
    let first = ana.get("?search=BANCO&limit=2").unwrap();
    assert_eq!(first.body["items"][0]["name"], "Banco da Vila");
    assert_eq!(first.body["items"][1]["name"], "Banco do Brasil");
    let next = first.body["next"].as_str().unwrap();
    let rest = ana.get(&format!("?search=banco&limit=2&cursor={next}"));
    assert_eq!(rest.unwrap().body["items"][0]["name"], "Banco Pan");
}

#[test]
fn a_bank_is_renamed_redrawn_archived_and_brought_back() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    let nubank = ana.named("Nubank").unwrap();
    let bank = nubank["id"].as_str().unwrap();
    let body = json!({"name": "Roxo"});
    let renamed = ana.act((&format!("PUT {bank}/name"), 1), body).unwrap();
    assert_eq!(renamed.body["name"], "Roxo", "{}", renamed.body);
    assert_eq!(renamed.body["known"], "nubank");
    let body = json!({"icon": null});
    let drawn = ana.act((&format!("PUT {bank}/icon"), 2), body).unwrap();
    assert_eq!(drawn.body["look"]["icon"], Value::Null, "{}", drawn.body);
    let archived = ana.act((&format!("PUT {bank}/archived"), 3), Value::Null);
    assert_eq!(archived.unwrap().body["archivedAt"], WHEN);
    let restored = ana.act((&format!("DELETE {bank}/archived"), 4), Value::Null);
    assert_eq!(restored.unwrap().body["archivedAt"], Value::Null);
    assert_eq!(ana.get(&format!("/{bank}")).unwrap().body["version"], 5);
    assert_eq!(
        ana.get("?limit=100").unwrap().body["items"]
            .as_array()
            .unwrap()
            .len(),
        20
    );
}

#[test]
fn a_refused_creation_answers_a_stable_code() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.create(json!({"id": MINE, "name": "Mine"})).unwrap();
    let cases = [
        (json!({"id": OTHER, "name": "nubank"}), 409, "name_taken"),
        (json!({"id": MINE, "name": "Two"}), 409, "already_exists"),
        (json!({"id": OTHER, "name": " "}), 422, "invalid_name"),
        (
            json!({"id": OTHER, "name": "x", "look": {"icon": "no"}}),
            422,
            "unknown_icon",
        ),
        (json!({"id": "bank", "name": "x"}), 400, "invalid_request"),
    ];
    for (body, status, code) in cases {
        let answer = ana.create(body).unwrap();
        refused(&answer, StatusCode::from_u16(status).unwrap(), code);
    }
}

#[test]
fn a_refused_action_answers_a_stable_code() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.create(json!({"id": MINE, "name": "Mine"})).unwrap();
    let act = |method: &str, version: u64| {
        let path = format!("{method} {MINE}/archived");
        ana.act((&path, version), Value::Null).unwrap()
    };
    let unprocessable = StatusCode::UNPROCESSABLE_ENTITY;
    refused(&act("DELETE", 1), unprocessable, "bank_not_archived");
    act("PUT", 1);
    refused(&act("PUT", 2), unprocessable, "bank_already_archived");
    let stale = StatusCode::PRECONDITION_FAILED;
    refused(&act("DELETE", 1), stale, "precondition_failed");
}

#[test]
fn a_change_states_its_version_in_if_match_only() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.create(json!({"id": MINE, "name": "Mine"})).unwrap();
    let path = format!("PUT /banks/{MINE}/name");
    let unstated = ana.ask(path.clone(), json!({"name": "Other"})).unwrap();
    let required = StatusCode::PRECONDITION_REQUIRED;
    refused(&unstated, required, "precondition_required");
    let body = json!({"name": "Other", "version": 1});
    let in_body = ana.seen((path, Some(1)), body).unwrap();
    refused(&in_body, StatusCode::BAD_REQUEST, "invalid_request");
}

#[test]
fn the_verb_paths_no_longer_answer() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.create(json!({"id": MINE, "name": "Mine"})).unwrap();
    for verb in [
        "rename",
        "change-icon",
        "change-color",
        "archive",
        "unarchive",
    ] {
        let line = format!("POST /banks/{MINE}/{verb}");
        let gone = ana.seen((line, Some(1)), json!({})).unwrap();
        refused(&gone, StatusCode::NOT_FOUND, "not_found");
    }
    assert_eq!(ana.get(&format!("/{MINE}")).unwrap().body["version"], 1);
}

#[test]
fn another_persons_bank_answers_as_a_missing_one() {
    let server = frozen(Registration::Open).unwrap();
    let ana = signed(&server, HER).unwrap();
    let bia = signed(&server, HIM).unwrap();
    ana.create(json!({"id": MINE, "name": "Mine"})).unwrap();
    let known = ana.named("Nubank").unwrap();
    for bank in [MINE, known["id"].as_str().unwrap()] {
        let read = bia.get(&format!("/{bank}")).unwrap();
        refused(&read, StatusCode::NOT_FOUND, "not_found");
        let body = json!({"name": "Taken over"});
        let renamed = bia.act((&format!("PUT {bank}/name"), 1), body).unwrap();
        refused(&renamed, StatusCode::NOT_FOUND, "not_found");
    }
    assert!(bia.named("Mine").is_err());
}
