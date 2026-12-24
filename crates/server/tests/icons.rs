//! The icon of tags, places and sources through the API, on SQLite.

use std::error::Error;

use axum::http::StatusCode;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
pub mod support;

use support::http::{Answer, Sent, send};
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
        let body = json!({"id": FIRST, "name": "Nubank", "icon": icon});
        self.send(format!("POST /{collection}"), body)
    }

    fn change(&self, collection: &str, body: Value) -> Outcome<Answer> {
        self.send(format!("POST /{collection}/{FIRST}/change-icon"), body)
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
        "id": FIRST, "name": "Nubank", "icon": icon, "color": null, "archivedAt": null,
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
        let body = json!({"icon": "gift", "version": 1});
        let changed = her.change(collection, body).unwrap();
        assert_eq!(changed.body, resource(2, &json!("gift")));
        assert_eq!(changed.headers["etag"], "\"2\"");
        let cleared = her.change(collection, json!({"icon": null, "version": 2}));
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
    let same = her.change("tags", json!({"icon": "gift", "version": 1}));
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
        assert_eq!(answer.body["params"]["field"], "icon");
        her.create(collection, &Value::Null).unwrap();
        let body = json!({"icon": "", "version": 1});
        refused(
            &her.change(collection, body).unwrap(),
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
    let silent = her.change("tags", json!({"version": 1})).unwrap();
    refused(&silent, StatusCode::BAD_REQUEST, "invalid_request");
    let unversioned = her.change("tags", json!({"icon": null})).unwrap();
    refused(
        &unversioned,
        StatusCode::PRECONDITION_REQUIRED,
        "precondition_required",
    );
    let stale = her.change("tags", json!({"icon": null, "version": 7}));
    refused(&stale.unwrap(), StatusCode::CONFLICT, "version_conflict");
}
