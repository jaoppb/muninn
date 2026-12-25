//! `voidedAt` of every kind through the API, on SQLite: the time of the voiding, and the same
//! after a rebuild from the events alone.

use std::error::Error;
use std::sync::Arc;

use muninn_core::calendar::Instant;
use muninn_shared::clock::ManualClock;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
pub mod support;

use support::http::{Sent, send, send_if_match};
use support::rebuild::rebuild;
use support::server::{HER, PASSWORD, Server, server_in, server_timed};

type Outcome<T> = Result<T, Box<dyn Error>>;

/// 2026-03-10T12:30:05.007Z, when v0.1.0 voided everything.
const VOIDED: i64 = 1_773_145_805_007;
const WRITTEN: &str = "2026-03-10T12:30:05.007Z";

/// `voidedAt` of each record as Ana reads it.
fn voided_at(server: &Server, paths: &[String]) -> Outcome<Vec<Value>> {
    let cookie = server.sign_in(HER.email, PASSWORD)?.cookie();
    let csrf = server.csrf(&cookie)?;
    let found = paths.iter().map(|path| {
        let sent = Sent {
            line: format!("GET {path}").leak(),
            body: Value::Null,
            cookie: cookie.clone(),
            csrf: csrf.clone(),
        };
        let body = send(&server.app, sent)?.body;
        Ok(body
            .get("voidedAt")
            .cloned()
            .unwrap_or_else(|| body.clone()))
    });
    found.collect()
}

const ACCOUNT: &str = "0198c0de-0000-7000-8000-0000000000a1";
const OTHER: &str = "0198c0de-0000-7000-8000-0000000000a2";
const BANK: &str = "0198c0de-0000-7000-8000-0000000000b1";
const CARD: &str = "0198c0de-0000-7000-8000-0000000000c1";
const PLACE: &str = "0198c0de-0000-7000-8000-0000000000f1";
const SOURCE: &str = "0198c0de-0000-7000-8000-0000000000d1";
const EXPENSE: &str = "0198c0de-0000-7000-8000-0000000000e1";
const INCOME: &str = "0198c0de-0000-7000-8000-0000000000e2";
const TRANSFER: &str = "0198c0de-0000-7000-8000-0000000000e3";
const PURCHASE: &str = "0198c0de-0000-7000-8000-0000000000e4";
const REFUND: &str = "0198c0de-0000-7000-8000-0000000000e5";

/// The records that are voided: the collection, the id and the version the voiding sees.
const RECORDS: [(&str, &str); 4] = [
    ("expenses", EXPENSE),
    ("incomes", INCOME),
    ("transfers", TRANSFER),
    ("refunds", REFUND),
];

/// What the records are made in.
fn places() -> [(&'static str, Value); 6] {
    let money = json!({"minorUnits": 10_000, "currency": "BRL"});
    let opening = json!({"balance": money, "date": "2026-02-10"});
    let account =
        |record, name| json!({"id": record, "name": name, "bankId": BANK, "opening": opening});
    let card = json!({"id": CARD, "name": "Roxinho", "issuer": {"bankId": BANK}, "limit": money,
        "cycle": {"closingDay": 3, "dueDay": 10}});
    [
        ("/banks", json!({"id": BANK, "name": "Coop"})),
        ("/accounts", account(ACCOUNT, "Conta")),
        ("/accounts", account(OTHER, "Outra")),
        ("/cards", card),
        ("/places", json!({"id": PLACE, "name": "Feira"})),
        ("/sources", json!({"id": SOURCE, "name": "Trabalho"})),
    ]
}

/// The records Ana makes before voiding.
fn creations() -> [(&'static str, Value); 4] {
    let small = json!({"minorUnits": 50});
    let expense = json!({"id": EXPENSE, "value": small, "date": "2026-03-01",
        "paidFrom": {"type": "account", "accountId": ACCOUNT, "method": {"type": "pix"}},
        "placeId": PLACE});
    let income = json!({"id": INCOME, "value": small, "date": "2026-03-01",
        "accountId": ACCOUNT, "sourceId": SOURCE, "method": {"type": "ted"}});
    let transfer = json!({"id": TRANSFER, "value": small, "date": "2026-03-01",
        "sourceAccountId": ACCOUNT, "destinationAccountId": OTHER});
    let purchase = json!({"id": PURCHASE, "value": small, "date": "2026-03-09",
        "paidFrom": {"type": "credit_card", "cardId": CARD}, "placeId": PLACE});
    [
        ("/expenses", expense),
        ("/incomes", income),
        ("/transfers", transfer),
        ("/expenses", purchase),
    ]
}

/// Creates everything, the refund last, then voids one record of each kind.
fn voided_by_ana(server: &Server) -> Outcome<Vec<Value>> {
    let cookie = server.sign_in(HER.email, PASSWORD)?.cookie();
    let csrf = server.csrf(&cookie)?;
    let sent = |line: String, body| Sent {
        line: line.leak(),
        body,
        cookie: cookie.clone(),
        csrf: csrf.clone(),
    };
    let refund = json!({"id": REFUND, "expenseId": PURCHASE, "value": {"minorUnits": 5},
        "date": "2026-03-10"});
    let made = places().into_iter().chain(creations());
    for (path, body) in made.chain([("/refunds", refund)]) {
        let answer = send(&server.app, sent(format!("POST {path}"), body))?;
        let created = answer.status.is_success();
        created
            .then_some(())
            .ok_or_else(|| format!("{path}: {answer:?}"))?;
    }
    let voided = RECORDS.iter().map(|(collection, record)| {
        let asked = sent(format!("PUT /{collection}/{record}/voided"), Value::Null);
        let answer = send_if_match(&server.app, asked, Some(1))?;
        Ok(answer.body)
    });
    voided.collect()
}

fn dates(records: &[Value]) -> Vec<Value> {
    let absent = |body: &Value| {
        body.get("voidedAt")
            .cloned()
            .unwrap_or_else(|| body.clone())
    };
    records.iter().map(absent).collect()
}

#[test]
fn every_kind_answers_when_it_was_voided_and_a_rebuild_keeps_it() {
    let clock = ManualClock::new(Instant::from_unix_millis(VOIDED));
    let server = server_timed(Registration::Open, Arc::new(clock)).unwrap();
    server.register(HER).unwrap();
    let voided = voided_by_ana(&server).unwrap();
    assert_eq!(dates(&voided), vec![json!(WRITTEN); 4]);
    let directory = server.directory.clone();
    drop(server);
    rebuild(&directory).unwrap();
    let again = server_in(directory, Registration::Open).unwrap();
    let paths = RECORDS.map(|(collection, record)| format!("/{collection}/{record}"));
    assert_eq!(voided_at(&again, &paths).unwrap(), vec![json!(WRITTEN); 4]);
}
