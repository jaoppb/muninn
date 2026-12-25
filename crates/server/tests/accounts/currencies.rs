//! The currencies the document offers, which the web app's forms list, all open an account.

use axum::http::StatusCode;
use muninn::openapi::document;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

use super::support::server::{HER, frozen};
use super::{FIRST, Outcome, opening, signed};

fn offered() -> Outcome<Vec<String>> {
    let document: Value = serde_json::from_str(&document()?)?;
    Ok(serde_json::from_value(
        document["x-offered-currencies"].clone(),
    )?)
}

fn opening_in(index: usize, currency: &str) -> Value {
    let id = format!("{}{index:03}", &FIRST[..FIRST.len() - 3]);
    let mut body = opening(&id);
    body["name"] = json!(currency);
    body["opening"]["balance"]["currency"] = json!(currency);
    body
}

#[test]
fn every_offered_currency_opens_an_account() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    let offered = offered().unwrap();
    assert!(!offered.is_empty());
    for (index, currency) in offered.iter().enumerate() {
        let answer = ana.open(opening_in(index, currency)).unwrap();
        assert_eq!(answer.status, StatusCode::CREATED, "{currency}");
        assert_eq!(answer.body["balance"]["currency"], json!(currency));
    }
}
