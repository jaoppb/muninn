//! What is refused, with its code.

use axum::http::StatusCode;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

use super::support::http::Answer;
use super::support::server::{HER, HIM, frozen, refused};
use super::{FIRST, Outcome, SECOND, Signed, opened, opening, signed, with};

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
