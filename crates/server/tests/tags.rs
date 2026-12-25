//! Tags through the API, on SQLite.

use std::error::Error;

use axum::http::{Method, StatusCode};
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
pub mod support;

use support::http::{Answer, ORIGIN, Sent, send, send_if_match};
use support::raw::{answer, raw};
use support::server::{HER, HIM, PASSWORD, Person, Server, WHEN, frozen, refused};

type Outcome<T> = Result<T, Box<dyn Error>>;

const CASA: &str = "0198c0de-0000-7000-8000-0000000000a1";
const LAZER: &str = "0198c0de-0000-7000-8000-0000000000a2";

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
        self.ask(format!("GET /tags{path}"), Value::Null)
    }

    fn create(&self, tag_id: &str, name: &str) -> Outcome<Answer> {
        let body = json!({"id": tag_id, "name": name});
        self.ask("POST /tags".to_owned(), body)
    }

    /// Changes `asked.0`, such as `PUT {id}/name`, seen at the version `asked.1`.
    fn act(&self, asked: (&str, u64), body: Value) -> Outcome<Answer> {
        let (method, path) = asked.0.split_once(' ').ok_or("no method")?;
        let sent = Sent {
            line: format!("{method} /tags/{path}").leak(),
            body,
            cookie: self.cookie.clone(),
            csrf: self.csrf.clone(),
        };
        send_if_match(&self.server.app, sent, Some(asked.1))
    }

    fn archive_if_match(&self, tag: &str, version: &str) -> Outcome<support::raw::Answer> {
        let path = format!("/api/v1/tags/{tag}/archived").leak();
        let headers = [
            ("origin", ORIGIN),
            ("content-type", "application/json"),
            ("cookie", self.cookie.as_str()),
            ("x-csrf-token", self.csrf.as_str()),
            ("if-match", version),
        ];
        answer(&self.server.app, raw(Method::PUT, path, &headers))
    }
}

/// Casa as a resource, at `version`.
fn resource(version: u64, name: &str, state: &str) -> Value {
    let archived = (state == "archived").then_some(WHEN);
    json!({"id": CASA, "name": name, "look": {"icon": null, "color": null}, "archivedAt": archived, "version": version})
}

fn renamed_and_archived(ana: &Signed<'_>) -> Outcome<[Value; 4]> {
    let name = format!("PUT {CASA}/name");
    let renamed = ana.act((&name, 1), json!({"name": "Lar"}))?;
    let archive = format!("PUT {CASA}/archived");
    let archived = ana.act((&archive, 2), Value::Null)?;
    let listed = ana.get("?archived=true")?;
    let active = ana.get("?archived=false")?;
    let active = json!(names(&active.body));
    Ok([renamed.body, archived.body, listed.body, active])
}

/// The names a list answered.
fn names(listed: &Value) -> Vec<&str> {
    let items = listed["items"].as_array().into_iter().flatten();
    items.filter_map(|item| item["name"].as_str()).collect()
}

fn renamed_then_archived() -> [Value; 4] {
    let archived = resource(3, "Lar", "archived");
    let listed = json!({"items": [archived], "next": null});
    let renamed = resource(2, "Lar", "active");
    // Only the built-in tag for carried interest is left active.
    let left = json!(["Juros"]);
    [renamed, archived, listed, left]
}

#[test]
fn a_person_creates_renames_archives_unarchives_and_lists_their_tags() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    let created = ana.create(CASA, " Casa ").unwrap();
    assert_eq!(created.status, StatusCode::CREATED);
    assert_eq!(created.body, resource(1, "Casa", "active"));
    assert_eq!(created.headers["etag"], "\"1\"");
    assert_eq!(created.headers["location"], format!("/api/v1/tags/{CASA}"));
    let answers = renamed_and_archived(&ana).unwrap();
    assert_eq!(answers, renamed_then_archived());
    let restore = format!("DELETE {CASA}/archived");
    let back = ana.act((&restore, 3), Value::Null).unwrap();
    assert_eq!(back.status, StatusCode::OK);
    assert_eq!(ana.get(&format!("/{CASA}")).unwrap().body, back.body);
}

#[test]
fn a_list_pages_by_cursor() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.create(CASA, "Casa").unwrap();
    ana.create(LAZER, "Lazer").unwrap();
    let interest = ana.get("?limit=1").unwrap();
    assert_eq!(names(&interest.body), ["Juros"]);
    let cursor = interest.body["next"].as_str().unwrap().to_owned();
    let first = ana.get(&format!("?limit=1&cursor={cursor}")).unwrap();
    assert_eq!(first.body["items"][0]["name"], "Lazer");
    assert_eq!(first.body["next"], LAZER);
    let rest = ana.get(&format!("?limit=1&cursor={LAZER}")).unwrap();
    assert_eq!(rest.body["items"][0]["name"], "Casa");
    assert_eq!(rest.body["next"], Value::Null);
}

type Refusals = Vec<(Answer, u16, &'static str)>;

/// Creations and actions an owner of Casa gets refused, with the status and code of each.
fn refused_writes(ana: &Signed<'_>) -> Outcome<Refusals> {
    let rename = format!("PUT {CASA}/name");
    let archive = format!("PUT {CASA}/archived");
    let unarchive = format!("DELETE {CASA}/archived");
    let unstated = ana.ask(format!("PUT /tags/{CASA}/archived"), Value::Null)?;
    let blank = json!({"name": ""});
    let unknown = json!({"nome": "x"});
    Ok(vec![
        (ana.create(LAZER, "CÁSA")?, 409, "name_taken"),
        (ana.create(CASA, "Outra")?, 409, "already_exists"),
        (ana.create(LAZER, "  ")?, 422, "invalid_name"),
        (ana.create("casa", "Outra")?, 400, "invalid_request"),
        (
            ana.act((&unarchive, 1), Value::Null)?,
            422,
            "tag_not_archived",
        ),
        (unstated, 428, "precondition_required"),
        (
            ana.act((&archive, 9), Value::Null)?,
            412,
            "precondition_failed",
        ),
        (ana.act((&rename, 1), blank)?, 422, "invalid_name"),
        (ana.act((&rename, 1), unknown)?, 400, "invalid_request"),
    ])
}

fn refused_reads(ana: &Signed<'_>) -> Outcome<Refusals> {
    Ok(vec![
        (ana.get("?limit=0")?, 400, "invalid_request"),
        (ana.get("?limit=101")?, 400, "invalid_request"),
        (ana.get("?cursor=x")?, 400, "invalid_request"),
        (ana.get("?sort=name")?, 400, "invalid_request"),
        (ana.get("/not-an-id")?, 404, "not_found"),
    ])
}

#[test]
fn a_refused_request_answers_a_stable_code() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.create(CASA, "Casa").unwrap();
    let writes = refused_writes(&ana).unwrap();
    let reads = refused_reads(&ana).unwrap();
    for (answer, status, code) in writes.into_iter().chain(reads) {
        refused(&answer, StatusCode::from_u16(status).unwrap(), code);
    }
}

#[test]
fn a_version_may_be_stated_as_if_match() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.create(CASA, "Casa").unwrap();
    let malformed = ana.archive_if_match(CASA, "1").unwrap();
    assert_eq!(malformed.status, StatusCode::BAD_REQUEST);
    let stale = ana.archive_if_match(CASA, "\"2\"").unwrap();
    assert_eq!(stale.status, StatusCode::PRECONDITION_FAILED);
    assert_eq!(stale.code(), "precondition_failed");
    let done = ana.archive_if_match(CASA, "\"1\"").unwrap();
    assert_eq!(done.status, StatusCode::OK);
    assert_eq!(done.header("etag"), "\"2\"");
}

/// What Bia gets for every request about the tag `tag_id`.
fn answers_about(bia: &Signed<'_>, tag_id: &str) -> Outcome<Vec<(StatusCode, Value)>> {
    let rename = format!("PUT {tag_id}/name");
    let archive = format!("PUT {tag_id}/archived");
    let unarchive = format!("DELETE {tag_id}/archived");
    let answers = [
        bia.get(&format!("/{tag_id}"))?,
        bia.act((&rename, 1), json!({"name": "x"}))?,
        bia.act((&archive, 1), Value::Null)?,
        bia.act((&unarchive, 1), Value::Null)?,
    ];
    let seen = answers
        .into_iter()
        .map(|answer| (answer.status, answer.body));
    Ok(seen.collect())
}

#[test]
fn another_person_cannot_see_or_change_a_tag() {
    let server = frozen(Registration::Open).unwrap();
    let ana = signed(&server, HER).unwrap();
    let bia = signed(&server, HIM).unwrap();
    let casa = ana.create(CASA, "Casa").unwrap();
    let theirs = answers_about(&bia, CASA).unwrap();
    assert_eq!(theirs, answers_about(&bia, LAZER).unwrap());
    assert_eq!(theirs[0].0, StatusCode::NOT_FOUND);
    assert_eq!(names(&bia.get("").unwrap().body), ["Juros"]);
    assert_eq!(ana.get(&format!("/{CASA}")).unwrap().body, casa.body);
    let same_name = bia.create(LAZER, "Casa").unwrap();
    assert_eq!(same_name.status, StatusCode::CREATED);
}
