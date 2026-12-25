//! The month each statement is named by, through changes of the card's days.

use axum::http::StatusCode;
use serde_json::{Value, json};

use super::support::server::HER;
use super::{CARD, HER_INTER, closed, picked, signed, statement_path, world};

/// The card of [`super::Signed::furnished`], due on the 5th: before its closing day.
fn redated() -> Value {
    json!({"name": "Roxinho", "issuer": {"bankId": HER_INTER},
        "limit": {"minorUnits": 500_000, "currency": "BRL"},
        "cycle": {"closingDay": 10, "dueDay": 5}})
}

#[test]
fn changing_the_days_of_a_card_does_not_rename_a_closed_statement() {
    let (server, clock) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    closed(&clock);
    let line = format!("PUT /cards/{CARD}/details");
    let edited = her.change((&line, 1), redated()).unwrap();
    assert_eq!(edited.status, StatusCode::OK, "{:?}", edited.body);
    let closed_one = her.get(&statement_path("2026-02-10")).unwrap().body;
    let paths = [
        "/month",
        "/neighbours/previousMonth",
        "/neighbours/nextMonth",
    ];
    // March closes under the new days, so it is April's: no statement is March's.
    let expected = [json!("2026-02"), json!("2026-01"), json!("2026-04")];
    assert_eq!(picked(&closed_one, paths), expected);
    let list = her.get(&format!("/cards/{CARD}/statements")).unwrap().body;
    let paths = ["/items/0/month", "/items/1/month"];
    let expected = [json!("2026-04"), json!("2026-02")];
    assert_eq!(picked(&list, paths), expected);
}

#[test]
fn the_month_view_names_the_statements_due_in_it() {
    let (server, clock) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    closed(&clock);
    let month = her.get("/months/2026-02").unwrap().body;
    let paths = ["/currencies/0/statementsDue/0/month"];
    assert_eq!(picked(&month, paths), [json!("2026-02")]);
}

/// The card of [`super::Signed::furnished`], closing on the 20th from now on.
fn closing_later() -> Value {
    json!({"name": "Roxinho", "issuer": {"bankId": HER_INTER},
        "limit": {"minorUnits": 500_000, "currency": "BRL"},
        "cycle": {"closingDay": 20, "dueDay": 27}})
}

#[test]
fn a_statement_starts_on_the_closing_date_before_it_by_the_days_of_each() {
    let (server, clock) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    closed(&clock);
    let line = format!("PUT /cards/{CARD}/details");
    let edited = her.change((&line, 1), closing_later()).unwrap();
    assert_eq!(edited.status, StatusCode::OK, "{:?}", edited.body);
    // The first statement of the card: the days it was registered with give the day before it.
    let first = her.get(&statement_path("2026-02-10")).unwrap().body;
    let period = json!({"firstDay": "2026-01-10", "closingDate": "2026-02-10"});
    assert_eq!(picked(&first, ["/period"]), [period]);
    // The one open across the change starts where the last one closed, then the new days hold.
    let across = her.get(&statement_path("2026-02-20")).unwrap().body;
    let after = her.get(&statement_path("2026-03-20")).unwrap().body;
    let days = [across, after].map(|found| picked(&found, ["/period/firstDay"]));
    assert_eq!(days, [[json!("2026-02-10")], [json!("2026-02-20")]]);
}
