//! Reading, choosing and clearing a time zone.

use axum::http::StatusCode;
use serde_json::{Value, json};

use super::support::server::{HER, HIM, refused};
use super::{SAO_PAULO, Signed, TOKYO, field, signed, world};

/// The chosen, default and effective zones, and the version.
fn seen(person: &Signed<'_>) -> Value {
    let found = person.get("/preferences/time-zone").unwrap();
    let paths = ["/chosen", "/default", "/effective", "/version"];
    paths.iter().map(|path| field(&found, path)).collect()
}

#[test]
fn a_person_chooses_a_zone_and_goes_back_to_the_default() {
    let (server, _) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    assert_eq!(seen(&her), json!([null, "UTC", "UTC", 0]));
    her.choose(TOKYO, 0).unwrap();
    assert_eq!(seen(&her), json!([TOKYO, "UTC", TOKYO, 1]));
    let line = ("DELETE /preferences/time-zone", 1);
    let cleared = her.change(line, Value::Null).unwrap();
    assert_eq!(cleared.status, StatusCode::OK, "{:?}", cleared.body);
    assert_eq!(seen(&her), json!([null, "UTC", "UTC", 2]));
}

#[test]
fn an_unknown_zone_and_a_version_already_replaced_are_refused() {
    let (server, _) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    let line = ("PUT /preferences/time-zone", 0);
    let unknown = her.change(line, json!({"zone": "Mars/Olympus"})).unwrap();
    let status = StatusCode::UNPROCESSABLE_ENTITY;
    refused(&unknown, status, "unknown_time_zone");
    her.choose(TOKYO, 0).unwrap();
    let stale = her.change(line, json!({"zone": SAO_PAULO})).unwrap();
    refused(
        &stale,
        StatusCode::PRECONDITION_FAILED,
        "precondition_failed",
    );
    assert_eq!(seen(&her), json!([TOKYO, "UTC", TOKYO, 1]));
}

/// Every page of the names, one after the other.
fn listed(person: &Signed<'_>) -> Vec<Value> {
    let mut names = Vec::new();
    let mut path = "/time-zones?limit=100".to_owned();
    while !path.is_empty() {
        let page = person.get(&path).unwrap();
        names.extend(page["items"].as_array().unwrap().clone());
        path = page["next"].as_str().map_or_else(String::new, next_page);
    }
    names
}

fn next_page(cursor: &str) -> String {
    format!("/time-zones?limit=100&cursor={cursor}")
}

#[test]
fn the_accepted_names_are_listed() {
    let (server, _) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    let names = listed(&her);
    for name in [TOKYO, SAO_PAULO, "UTC"] {
        assert!(names.contains(&json!(name)), "{name}");
    }
}

#[test]
fn a_person_neither_reads_nor_changes_the_zone_of_another() {
    let (server, _) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.choose(TOKYO, 0).unwrap();
    let him = signed(&server, HIM).unwrap();
    assert_eq!(seen(&him), json!([null, "UTC", "UTC", 0]));
    him.choose(SAO_PAULO, 0).unwrap();
    assert_eq!(seen(&her), json!([TOKYO, "UTC", TOKYO, 1]));
}
