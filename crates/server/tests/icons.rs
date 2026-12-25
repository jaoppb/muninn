//! The icon of tags, places and sources through the API, on SQLite.

use std::error::Error;

use axum::http::StatusCode;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
pub mod support;

use support::http::{Answer, Sent, send, send_if_match};
use support::server::{HER, PASSWORD, Server, refused, server};

type Outcome<T> = Result<T, Box<dyn Error>>;

const FIRST: &str = "0198c0de-0000-7000-8000-0000000000c1";
const COLLECTIONS: [&str; 3] = ["tags", "places", "sources"];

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

    fn create(&self, collection: &str, icon: &Value) -> Outcome<Answer> {
        let body = json!({"id": FIRST, "name": "Nubank", "look": {"icon": icon}});
        self.send(format!("POST /{collection}"), body)
    }

    fn redraw(&self, asked: (&str, u64), body: Value) -> Outcome<Answer> {
        let line = format!("PUT /{}/{FIRST}/icon", asked.0);
        self.change((&line, asked.1), body)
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

fn resource(version: u64, icon: &Value) -> Value {
    json!({
        "id": FIRST, "name": "Nubank", "look": {"icon": icon, "color": null}, "archivedAt": null,
        "version": version,
    })
}

#[test]
fn an_item_is_created_with_its_icon_changes_it_and_clears_it() {
    let server = server(Registration::Closed).unwrap();
    let her = signed(&server).unwrap();
    for collection in COLLECTIONS {
        let created = her.create(collection, &json!("brand-nubank")).unwrap();
        assert_eq!(created.status, StatusCode::CREATED, "{collection}");
        assert_eq!(created.body, resource(1, &json!("brand-nubank")));
        let body = json!({"icon": "gift"});
        let changed = her.redraw((collection, 1), body).unwrap();
        assert_eq!(changed.body, resource(2, &json!("gift")));
        assert_eq!(changed.headers["etag"], "\"2\"");
        let cleared = her.redraw((collection, 2), json!({"icon": null}));
        assert_eq!(cleared.unwrap().body, resource(3, &Value::Null));
    }
}

#[test]
fn a_creation_without_an_icon_answers_null_even_for_a_brand_name() {
    let server = server(Registration::Closed).unwrap();
    let her = signed(&server).unwrap();
    let body = json!({"id": FIRST, "name": "Nubank"});
    let created = her.send("POST /tags".to_owned(), body).unwrap();
    assert_eq!(created.body, resource(1, &Value::Null));
}

#[test]
fn the_same_icon_answers_the_item_without_a_new_version() {
    let server = server(Registration::Closed).unwrap();
    let her = signed(&server).unwrap();
    her.create("tags", &json!("gift")).unwrap();
    let same = her.redraw(("tags", 1), json!({"icon": "gift"}));
    let same = same.unwrap();
    assert_eq!(same.status, StatusCode::OK);
    assert_eq!(same.body, resource(1, &json!("gift")));
}

#[test]
fn a_key_outside_the_catalogue_is_refused() {
    let server = server(Registration::Closed).unwrap();
    let her = signed(&server).unwrap();
    for collection in COLLECTIONS {
        let answer = her.create(collection, &json!("landmark")).unwrap();
        refused(&answer, StatusCode::UNPROCESSABLE_ENTITY, "unknown_icon");
        assert_eq!(answer.body["params"]["field"], "look.icon");
        her.create(collection, &Value::Null).unwrap();
        let body = json!({"icon": ""});
        refused(
            &her.redraw((collection, 1), body).unwrap(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "unknown_icon",
        );
    }
}

#[test]
fn a_change_of_icon_must_state_the_icon_and_the_version() {
    let server = server(Registration::Closed).unwrap();
    let her = signed(&server).unwrap();
    her.create("tags", &json!("gift")).unwrap();
    let silent = her.redraw(("tags", 1), json!({})).unwrap();
    refused(&silent, StatusCode::BAD_REQUEST, "invalid_request");
    let line = format!("PUT /tags/{FIRST}/icon");
    let unversioned = her.send(line, json!({"icon": null})).unwrap();
    refused(
        &unversioned,
        StatusCode::PRECONDITION_REQUIRED,
        "precondition_required",
    );
    let stale = her.redraw(("tags", 7), json!({"icon": null})).unwrap();
    refused(
        &stale,
        StatusCode::PRECONDITION_FAILED,
        "precondition_failed",
    );
}
