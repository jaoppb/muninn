//! Every refusal of `/cards` answers a stable code and names the field at fault.

use axum::http::{Method, StatusCode};
use muninn_shared::config::Registration;
use serde_json::{Value, json};

use super::support::http::{Answer, ORIGIN};
use super::support::raw::{self, Raw};
use super::support::server::{HER, WHEN, frozen, refused};
use super::{FIRST, HER_INTER, Outcome, SECOND, Signed, edited_values, registration, signed, with};

/// An answer, the status and code it must have, and the field it must name.
type Refusals = Vec<(Answer, u16, &'static str, &'static str)>;

const CLOSING: &str = "cycle.closingDay";
const DUE: &str = "cycle.dueDay";

/// A registration of a second card with `field` replaced.
fn registration_with(field: &str, value: Value) -> Value {
    with(registration(SECOND), field, value)
}

impl Signed<'_> {
    /// `act` stating the version in `If-Match`.
    pub(crate) fn matching(
        &self,
        asked: (&str, &str),
        body: &Value,
    ) -> Outcome<(StatusCode, Value)> {
        let (path, tag) = asked;
        let request = Raw {
            line: (Method::PUT, format!("/api/v1/cards/{path}").leak()),
            headers: vec![
                ("content-type", "application/json".to_owned()),
                ("origin", ORIGIN.to_owned()),
                ("cookie", self.cookie.clone()),
                ("x-csrf-token", self.csrf.clone()),
                ("if-match", tag.to_owned()),
            ],
            body: body.to_string(),
            peer: "127.0.0.1:1000",
        };
        let answer = raw::answer(&self.server.app, request)?;
        Ok((answer.status, answer.body))
    }
}

fn refused_values(ana: &Signed<'_>) -> Outcome<Refusals> {
    let send = |field, value| ana.register_card(registration_with(field, value));
    let unknown = json!({"minorUnits": 1, "currency": "ZZZ"});
    let zero = json!({"minorUnits": 0});
    Ok(vec![
        (send("name", json!("  "))?, 422, "invalid_name", "name"),
        (
            send("name", json!("4111 1111 1111 1111"))?,
            422,
            "invalid_name",
            "name",
        ),
        (send("limit", zero)?, 422, "invalid_amount", "limit"),
        (send("limit", unknown)?, 422, "unknown_currency", "limit"),
        (send(CLOSING, json!(0))?, 422, "invalid_day", CLOSING),
        (send(DUE, json!(32))?, 422, "invalid_day", DUE),
    ])
}

/// What a card says of where it is from.
fn refused_origins(ana: &Signed<'_>) -> Outcome<Refusals> {
    let send = |field, value| ana.register_card(registration_with(field, value));
    Ok(vec![
        (
            send("issuer.bankId", json!("x"))?,
            422,
            "unknown_bank",
            "issuer.bankId",
        ),
        (
            send("issuer.product", json!("ultravioleta"))?,
            422,
            "unknown_card_product",
            "issuer.product",
        ),
        (
            send("issuer.lastFour", json!("12345"))?,
            422,
            "invalid_last_four",
            "issuer.lastFour",
        ),
    ])
}

fn refused_registrations(ana: &Signed<'_>) -> Outcome<Refusals> {
    let send = |field, value| ana.register_card(registration_with(field, value));
    let taken = ana.register_card(registration(FIRST))?;
    Ok(vec![
        (taken, 409, "already_exists", "id"),
        (send("id", json!("card"))?, 400, "invalid_request", "id"),
        (send("bank", json!("x"))?, 400, "invalid_request", "bank"),
        (
            send("bankId", json!("x"))?,
            400,
            "invalid_request",
            "bankId",
        ),
        (
            send("number", json!("x"))?,
            400,
            "invalid_request",
            "number",
        ),
        (send("cvv", json!("123"))?, 400, "invalid_request", "cvv"),
    ])
}

fn refused_actions(ana: &Signed<'_>) -> Outcome<Refusals> {
    let edit = format!("PUT {FIRST}/details");
    let archive = format!("PUT {FIRST}/archived");
    let dollars = json!({"minorUnits": 1, "currency": "USD"});
    let mismatch = ana.act((&edit, 1), with(edited_values(), "limit", dollars))?;
    let late = ana.act((&edit, 1), with(edited_values(), "cycle.dueDay", json!(32)))?;
    let stale = ana.act((&archive, 9), Value::Null)?;
    let unversioned = ana.ask(format!("PUT /cards/{FIRST}/archived"), Value::Null)?;
    ana.act((&archive, 1), Value::Null)?;
    let closed = ana.act((&edit, 2), edited_values())?;
    let again = ana.act((&archive, 2), Value::Null)?;
    Ok(vec![
        (mismatch, 422, "currency_mismatch", "limit"),
        (late, 422, "invalid_day", "cycle.dueDay"),
        (stale, 412, "precondition_failed", ""),
        (unversioned, 428, "precondition_required", ""),
        (closed, 422, "card_archived", ""),
        (again, 422, "card_archived", ""),
    ])
}

#[test]
fn a_refused_request_answers_a_stable_code_and_field() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.register_card(registration(FIRST)).unwrap();
    let refusals = [
        refused_values(&ana).unwrap(),
        refused_origins(&ana).unwrap(),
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
fn an_archived_bank_is_kept_by_its_card_and_taken_by_no_other() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.register_card(registration(FIRST)).unwrap();
    let archive = format!("PUT /banks/{HER_INTER}/archived");
    ana.seen((archive, 1), Value::Null).unwrap();
    let new = ana.register_card(registration(SECOND)).unwrap();
    refused(&new, StatusCode::UNPROCESSABLE_ENTITY, "archived_bank");
    let kept = with(edited_values(), "issuer.bankId", json!(HER_INTER));
    let kept = with(kept, "issuer.product", json!("black"));
    let details = format!("PUT {FIRST}/details");
    let edited = ana.act((&details, 1), kept).unwrap();
    assert_eq!(edited.status, StatusCode::OK, "{}", edited.body);
    assert_eq!(edited.body["issuer"]["bank"]["archivedAt"], WHEN);
}

#[test]
fn if_match_must_be_one_quoted_version_and_current() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.register_card(registration(FIRST)).unwrap();
    let archive = format!("{FIRST}/archived");
    let (status, body) = ana.matching((&archive, "1"), &json!({})).unwrap();
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    let (status, body) = ana.matching((&archive, "\"9\""), &json!({})).unwrap();
    assert_eq!(status, StatusCode::PRECONDITION_FAILED, "{body}");
    assert_eq!(body["code"], "precondition_failed");
}
