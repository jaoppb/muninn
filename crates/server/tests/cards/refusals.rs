//! Every refusal of `/cards` answers a stable code and names the field at fault.

use axum::http::StatusCode;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

use super::support::http::Answer;
use super::support::server::{HER, refused, server};
use super::{FIRST, Outcome, SECOND, Signed, edited_values, registration, signed, with};

/// An answer, the status and code it must have, and the field it must name.
type Refusals = Vec<(Answer, u16, &'static str, &'static str)>;

/// A registration of a second card with `field` replaced.
fn registration_with(field: &str, value: Value) -> Value {
    with(registration(SECOND), field, value)
}

fn refused_values(ana: &Signed<'_>) -> Outcome<Refusals> {
    let send = |field, value| ana.register_card(registration_with(field, value));
    let unknown = json!({"minorUnits": 1, "currency": "ZZZ"});
    let zero = json!({"minorUnits": 0});
    Ok(vec![
        (send("name", json!("  "))?, 422, "invalid_name", "name"),
        (send("issuer", json!(""))?, 422, "invalid_name", "issuer"),
        (send("limit", zero)?, 422, "invalid_amount", "limit"),
        (send("limit", unknown)?, 422, "unknown_currency", "limit"),
        (
            send("closingDay", json!(0))?,
            422,
            "invalid_day",
            "closingDay",
        ),
        (send("dueDay", json!(32))?, 422, "invalid_day", "dueDay"),
    ])
}

fn refused_registrations(ana: &Signed<'_>) -> Outcome<Refusals> {
    let send = |field, value| ana.register_card(registration_with(field, value));
    let taken = ana.register_card(registration(FIRST))?;
    Ok(vec![
        (taken, 409, "already_exists", "id"),
        (send("id", json!("card"))?, 400, "invalid_request", "id"),
        (send("bank", json!("x"))?, 400, "invalid_request", "bank"),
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
        refused_values(&ana).unwrap(),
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
    let (status, body) = ana.matching((&archive, "\"2\""), &both).unwrap();
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    let (status, body) = ana.matching((&archive, "\"9\""), &json!({})).unwrap();
    assert_eq!(status, StatusCode::PRECONDITION_FAILED, "{body}");
    assert_eq!(body["code"], "precondition_failed");
}
