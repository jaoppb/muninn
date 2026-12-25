//! Places and sources through the API, on SQLite.

use std::error::Error;

use axum::http::StatusCode;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
pub mod support;

use support::http::{Answer, Sent, send, send_if_match};
use support::server::{HER, PASSWORD, Server, WHEN, frozen, refused};

type Outcome<T> = Result<T, Box<dyn Error>>;

const FIRST: &str = "0198c0de-0000-7000-8000-0000000000b1";
const SECOND: &str = "0198c0de-0000-7000-8000-0000000000b2";
const THIRD: &str = "0198c0de-0000-7000-8000-0000000000b3";

/// Whoever sends, with the cookie and token of their session, if any.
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

/// Mercado as a resource, at `version`.
fn resource(version: u64, state: &str) -> Value {
    let archived = (state == "archived").then_some(WHEN);
    json!({"id": FIRST, "name": "Mercado", "look": {"icon": null, "color": null}, "archivedAt": archived, "version": version})
}

/// Creates, renames, archives, lists and gets one item: each status and body.
fn lived(her: &Signed<'_>, collection: &str) -> Outcome<[(StatusCode, Value); 5]> {
    let path = format!("PUT /{collection}/{FIRST}");
    let new = json!({"id": FIRST, "name": "Feira"});
    let renamed = json!({"name": "Mercado"});
    let listed = format!("GET /{collection}?archived=true");
    let answers = [
        her.send(format!("POST /{collection}"), new)?,
        her.change((&format!("{path}/name"), 1), renamed)?,
        her.change((&format!("{path}/archived"), 2), Value::Null)?,
        her.send(listed, Value::Null)?,
        her.send(format!("GET /{collection}/{FIRST}"), Value::Null)?,
    ];
    Ok(answers.map(|answer| (answer.status, answer.body)))
}

/// What `lived` answers.
fn life() -> [(StatusCode, Value); 5] {
    let created = json!({"id": FIRST, "name": "Feira", "look": {"icon": null, "color": null}, "archivedAt": null, "version": 1});
    let items = json!({"items": [resource(3, "archived")], "next": null});
    [
        (StatusCode::CREATED, created),
        (StatusCode::OK, resource(2, "active")),
        (StatusCode::OK, resource(3, "archived")),
        (StatusCode::OK, items),
        (StatusCode::OK, resource(3, "archived")),
    ]
}

/// The codes of a taken name, a second archive and a second unarchive.
fn refusals(her: &Signed<'_>, collection: &str) -> Outcome<[Value; 3]> {
    let same = json!({"id": SECOND, "name": "MERCADO"});
    let taken = her.send(format!("POST /{collection}"), same)?;
    let path = format!("/{collection}/{FIRST}/archived");
    let restore = format!("DELETE {path}");
    let again = her.change((&format!("PUT {path}"), 3), Value::Null)?;
    her.change((&restore, 3), Value::Null)?;
    let twice = her.change((&restore, 4), Value::Null)?;
    Ok([taken, again, twice].map(|answer| answer.body.get("code").cloned().unwrap_or_default()))
}

#[test]
fn a_person_keeps_places_and_sources_apart() {
    let server = frozen(Registration::Open).unwrap();
    let her = signed(&server).unwrap();
    for (collection, kind) in [("places", "place"), ("sources", "source")] {
        assert_eq!(lived(&her, collection).unwrap(), life(), "{collection}");
        let archived = format!("{kind}_already_archived");
        let active = format!("{kind}_not_archived");
        let expected = [json!("name_taken"), json!(archived), json!(active)];
        assert_eq!(refusals(&her, collection).unwrap(), expected);
    }
}
/// The names one search lists, and where the next page starts.
fn found(her: &Signed<'_>, path: &str) -> Outcome<(Vec<String>, Option<String>)> {
    let body = her.send(format!("GET {path}"), Value::Null)?.body;
    let items = body.get("items").and_then(Value::as_array);
    let listed = items.ok_or("items")?.iter();
    let names = listed.filter_map(|item| item.get("name").and_then(Value::as_str));
    let next = body.get("next").and_then(Value::as_str).map(str::to_owned);
    Ok((names.map(str::to_owned).collect(), next))
}

/// Creates three items, two of them holding "sao joao".
fn three(her: &Signed<'_>, collection: &str) -> Outcome<()> {
    let names = ["Padaria São João", "Feira", "SÃO  JOÃO Posto"];
    for (item, name) in [FIRST, SECOND, THIRD].into_iter().zip(names) {
        let new = json!({"id": item, "name": name});
        her.send(format!("POST /{collection}"), new)?;
    }
    Ok(())
}

#[test]
fn the_named_lists_are_searched_by_part_of_the_name() {
    let server = frozen(Registration::Open).unwrap();
    let her = signed(&server).unwrap();
    for collection in ["tags", "places", "sources"] {
        three(&her, collection).unwrap();
        let first = format!("/{collection}?search=%20sao%20%20JOAO&limit=1&archived=false");
        let (names, next) = found(&her, &first).unwrap();
        assert_eq!(names, ["SÃO JOÃO Posto"], "{collection}");
        let rest = format!("{first}&cursor={}", next.unwrap());
        let (names, next) = found(&her, &rest).unwrap();
        assert_eq!((names, next), (vec!["Padaria São João".to_owned()], None));
        let (blank, _) = found(&her, &format!("/{collection}?search=%20")).unwrap();
        // A person also has the built-in tag for carried interest.
        let made = 3 + usize::from(collection == "tags");
        assert_eq!(blank.len(), made, "{collection}");
        let twice = format!("GET /{collection}?search=a&search=b");
        let answer = her.send(twice, Value::Null).unwrap();
        assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{collection}");
    }
}

#[test]
fn places_and_sources_need_a_session() {
    let server = frozen(Registration::Open).unwrap();
    let nobody = Signed {
        server: &server,
        cookie: String::new(),
        csrf: String::new(),
    };
    for collection in ["places", "sources"] {
        let answer = nobody.send(format!("GET /{collection}"), Value::Null);
        refused(
            &answer.unwrap(),
            StatusCode::UNAUTHORIZED,
            "unauthenticated",
        );
    }
}
