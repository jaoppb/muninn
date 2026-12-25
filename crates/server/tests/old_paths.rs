//! The paths that read as commands, which ADR 0017 replaced, answer nothing.

use axum::http::StatusCode;
use muninn_shared::config::Registration;
use serde_json::json;

#[cfg(test)]
pub mod support;

use support::server::{refused, server};

const RECORD: &str = "0198c0de-0000-7000-8000-0000000000a1";

const NAMED: [&str; 5] = ["accounts", "banks", "tags", "places", "sources"];
const LOOKS: [&str; 6] = ["accounts", "banks", "cards", "tags", "places", "sources"];
const RESTORED: [&str; 4] = ["banks", "tags", "places", "sources"];
const ENTERED: [&str; 4] = ["expenses", "incomes", "transfers", "refunds"];

/// `/{collection}/{id}/{verb}` for every collection and verb.
fn under<'verb>(
    collections: &'verb [&'verb str],
    verbs: &'verb [&'verb str],
) -> impl Iterator<Item = String> + 'verb {
    collections.iter().flat_map(move |collection| {
        let record = move |verb| format!("/{collection}/{RECORD}/{verb}");
        verbs.iter().map(record)
    })
}

fn old_paths() -> Vec<String> {
    let statement = format!("/cards/{RECORD}/statements/2026-02-10");
    let statements = ["pay", "void-payment", "change-due-date"];
    let statements = statements.map(|verb| format!("{statement}/{verb}"));
    let single = [
        format!("/cards/{RECORD}/edit"),
        format!("/cards/{RECORD}/change-installment-refund"),
        format!("/accounts/{RECORD}/correct-opening"),
        "/sessions/current/sign-out".to_owned(),
    ];
    under(&NAMED, &["rename"])
        .chain(under(&LOOKS, &["change-icon", "change-color", "archive"]))
        .chain(under(&RESTORED, &["unarchive"]))
        .chain(under(&ENTERED, &["amend", "void"]))
        .chain(statements)
        .chain(single)
        .collect()
}

#[test]
fn no_old_path_answers() {
    let server = server(Registration::Closed).unwrap();
    let paths = old_paths();
    for path in paths {
        let line = format!("POST {path}").leak();
        let answer = server.post(line, json!({})).unwrap();
        refused(&answer, StatusCode::NOT_FOUND, "not_found");
    }
}
