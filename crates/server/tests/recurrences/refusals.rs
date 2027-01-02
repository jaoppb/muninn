//! What the API refuses about recurrences.

use axum::http::StatusCode;
use serde_json::{Value, json};

use super::support::server::{HER, HIM, refused};
use super::{OTHER, Outcome, PLACE, RENT, Signed, rent, renting, signed, world};

#[test]
fn a_recurrence_naming_an_unknown_record_is_refused() {
    let server = world().unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.furnished().unwrap();
    let mut unknown = rent();
    unknown["terms"]["placeId"] = json!(OTHER);
    let answer = ana.post("/recurrences", unknown).unwrap();
    refused(&answer, StatusCode::UNPROCESSABLE_ENTITY, "unknown_place");
}

#[test]
fn a_recurrence_naming_an_archived_record_is_refused() {
    let server = world().unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.furnished().unwrap();
    ana.change((&format!("PUT /places/{PLACE}/archived"), 1), Value::Null)
        .unwrap();
    let answer = ana.post("/recurrences", rent()).unwrap();
    refused(&answer, StatusCode::UNPROCESSABLE_ENTITY, "place_archived");
}

#[test]
fn an_id_declares_one_recurrence() {
    let server = world().unwrap();
    let ana = renting(&server).unwrap();
    let again = ana.post("/recurrences", rent()).unwrap();
    refused(&again, StatusCode::CONFLICT, "already_exists");
}

#[test]
fn an_ended_recurrence_takes_no_change() {
    let server = world().unwrap();
    let ana = renting(&server).unwrap();
    let ended = format!("PUT /recurrences/{RENT}/ended");
    ana.change((&ended, 1), Value::Null).unwrap();
    let paused = format!("PUT /recurrences/{RENT}/paused");
    let answer = ana.change((&paused, 2), Value::Null).unwrap();
    refused(&answer, StatusCode::CONFLICT, "recurrence_ended");
}

#[test]
fn a_change_from_an_old_version_is_refused() {
    let server = world().unwrap();
    let ana = renting(&server).unwrap();
    let paused = format!("PUT /recurrences/{RENT}/paused");
    ana.change((&paused, 1), Value::Null).unwrap();
    let ended = format!("PUT /recurrences/{RENT}/ended");
    let answer = ana.change((&ended, 1), Value::Null).unwrap();
    refused(
        &answer,
        StatusCode::PRECONDITION_FAILED,
        "precondition_failed",
    );
}

/// Every address of Ana's rent answers `other` as if it did not exist.
fn hidden_from(other: &Signed<'_>) -> Outcome<()> {
    let one = format!("/recurrences/{RENT}");
    let dates = format!("{one}/dates?from=2026-01-01&to=2026-12-31");
    for path in [one.clone(), dates] {
        refused(&other.get(&path)?, StatusCode::NOT_FOUND, "not_found");
    }
    for line in [
        format!("PUT {one}/paused"),
        format!("DELETE {one}/paused"),
        format!("PUT {one}/ended"),
    ] {
        let answer = other.change((&line, 1), Value::Null)?;
        refused(&answer, StatusCode::NOT_FOUND, "not_found");
    }
    Ok(())
}

#[test]
fn one_person_cannot_read_or_change_the_recurrences_of_another() {
    let server = world().unwrap();
    let ana = renting(&server).unwrap();
    let bia = signed(&server, HIM).unwrap();
    hidden_from(&bia).unwrap();
    assert_eq!(bia.get("/recurrences").unwrap().body["items"], json!([]));
    let unchanged = ana.get(&format!("/recurrences/{RENT}")).unwrap().body;
    assert_eq!(unchanged["version"], json!(1), "{unchanged}");
}

#[test]
fn a_limit_holds_only_the_fields_of_its_type() {
    let server = world().unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.furnished().unwrap();
    let mut both = rent();
    both["limit"] = json!({"type": "times", "times": 2, "until": "2026-12-31"});
    let answer = ana.post("/recurrences", both).unwrap();
    refused(&answer, StatusCode::BAD_REQUEST, "field_not_accepted");
}

#[test]
fn a_field_of_another_type_is_named_wherever_the_union_is() {
    let server = world().unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.furnished().unwrap();
    for (union, field) in [("rule", "weekday"), ("terms", "sourceId")] {
        let mut mixed = rent();
        mixed[union][field] = json!("friday");
        let answer = ana.post("/recurrences", mixed).unwrap();
        refused(&answer, StatusCode::BAD_REQUEST, "field_not_accepted");
        assert_eq!(answer.body["params"]["field"], format!("{union}.{field}"));
    }
    let mut both = rent();
    both["terms"]["paidFrom"]["cardId"] = json!(OTHER);
    let answer = ana.post("/recurrences", both).unwrap();
    assert_eq!(answer.body["params"]["field"], "terms.paidFrom.cardId");
}
