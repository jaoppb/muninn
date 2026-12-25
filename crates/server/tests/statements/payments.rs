//! A payment at its own address, and what the addresses before it answer.

use axum::http::StatusCode;
use serde_json::{Value, json};

use super::support::http::{Answer, Sent, send};
use super::support::server::{HER, HIM, Server, refused};
use super::{CARD, PAYMENT, Signed, closed, payment, signed, signed_again, statement_path, world};

const CLOSING: &str = "2026-02-10";

fn payment_path(payment_id: &str) -> String {
    format!("{}/payments/{payment_id}", statement_path(CLOSING))
}

fn header<'answer>(answer: &'answer Answer, name: &str) -> &'answer str {
    let value = answer.headers.get(name);
    value
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
}

/// February's statement, closed and paid in part, with what the payment answered.
fn paid() -> (Server, Answer) {
    let (server, clock) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    closed(&clock);
    let paid = her.pay((CLOSING, 1), payment(5_000, None)).unwrap();
    (server, paid)
}

/// Sends `line` with no `If-Match`.
fn unstated(her: &Signed<'_>, line: String, body: Value) -> Answer {
    let sent = Sent {
        line: line.leak(),
        body,
        cookie: her.cookie.clone(),
        csrf: her.csrf.clone(),
    };
    send(&her.server.app, sent).unwrap()
}

#[test]
fn paying_names_the_new_payment_which_reads_as_the_statement_lists_it() {
    let (server, paid) = paid();
    assert_eq!(paid.status, StatusCode::CREATED, "{}", paid.body);
    let location = format!("/api/v1{}", payment_path(PAYMENT));
    assert_eq!(header(&paid, "location"), location);
    assert_eq!(header(&paid, "etag"), "\"2\"");
    let her = signed_again(&server).unwrap();
    let read = her.get(&payment_path(PAYMENT)).unwrap();
    assert_eq!(read.status, StatusCode::OK, "{}", read.body);
    assert_eq!(header(&read, "etag"), "\"2\"");
    assert_eq!(read.body, paid.body["payments"][0]);
}

#[test]
fn a_payment_that_is_unknown_voided_or_of_another_statement_is_not_found() {
    let (server, _) = paid();
    let her = signed_again(&server).unwrap();
    let unknown = "0198c0de-0000-7000-8000-00000000ffff";
    let elsewhere = format!("{}/payments/{PAYMENT}", statement_path("2026-03-10"));
    for path in [payment_path(unknown), payment_path("payment"), elsewhere] {
        let answer = her.get(&path).unwrap();
        refused(&answer, StatusCode::NOT_FOUND, "not_found");
    }
    let void = format!("PUT {}/voided", payment_path(PAYMENT));
    her.change((&void, 2), Value::Null).unwrap();
    let gone = her.get(&payment_path(PAYMENT)).unwrap();
    refused(&gone, StatusCode::NOT_FOUND, "not_found");
}

#[test]
fn another_persons_payment_reads_as_a_missing_one() {
    let (server, _) = paid();
    let him = signed(&server, HIM).unwrap();
    let read = him.get(&payment_path(PAYMENT)).unwrap();
    refused(&read, StatusCode::NOT_FOUND, "not_found");
}

#[test]
fn a_statement_change_without_if_match_is_refused() {
    let (server, _) = paid();
    let her = signed_again(&server).unwrap();
    let base = statement_path(CLOSING);
    let changes = [
        (format!("POST {base}/payments"), payment(100, None)),
        (format!("PUT {}/voided", payment_path(PAYMENT)), Value::Null),
        (
            format!("PUT {base}/due-date"),
            json!({"dueDate": "2026-02-21"}),
        ),
    ];
    for (line, body) in changes {
        let answer = unstated(&her, line, body);
        let required = StatusCode::PRECONDITION_REQUIRED;
        refused(&answer, required, "precondition_required");
    }
}

#[test]
fn the_verb_paths_of_cards_and_statements_no_longer_answer() {
    let (server, _) = paid();
    let her = signed_again(&server).unwrap();
    let base = statement_path(CLOSING);
    let cards = [
        "edit",
        "change-icon",
        "change-color",
        "change-installment-refund",
        "archive",
    ];
    let cards = cards.map(|verb| format!("POST /cards/{CARD}/{verb}"));
    let statements = ["pay", "void-payment", "change-due-date"];
    let statements = statements.map(|verb| format!("POST {base}/{verb}"));
    for line in cards.into_iter().chain(statements) {
        let answer = her.change((&line, 2), json!({})).unwrap();
        refused(&answer, StatusCode::NOT_FOUND, "not_found");
    }
}
