//! Refunds of card purchases through the API, on SQLite.

use std::error::Error;
use std::sync::Arc;

use axum::http::StatusCode;
use muninn_core::calendar::Instant;
use muninn_shared::clock::ManualClock;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
mod balances;
#[cfg(test)]
#[path = "../support/mod.rs"]
pub mod support;

use support::http::{Answer, Sent, send, send_if_match};
use support::server::{HER, HER_INTER, HIM, PASSWORD, Person, Server, refused, server_timed};

type Outcome<T> = Result<T, Box<dyn Error>>;

const CARD: &str = "0198c0de-0000-7000-8000-0000000000d1";
const PLACE: &str = "0198c0de-0000-7000-8000-0000000000b1";
const TAG: &str = "0198c0de-0000-7000-8000-0000000000c1";
const EXPENSE: &str = "0198c0de-0000-7000-8000-0000000000e1";
const REFUND: &str = "0198c0de-0000-7000-8000-0000000000f1";

/// 2026-02-05, UTC: the statement closing on 2026-02-10 is open.
const NOW: i64 = 1_770_249_600_000;

/// A signed-in person.
struct Signed<'server> {
    server: &'server Server,
    cookie: String,
    csrf: String,
}

fn signed(server: &Server, person: Person) -> Outcome<Signed<'_>> {
    server.register(person)?;
    let cookie = server.sign_in(person.email, PASSWORD)?.cookie();
    let csrf = server.csrf(&cookie)?;
    Ok(Signed {
        server,
        cookie,
        csrf,
    })
}

impl Signed<'_> {
    fn send(&self, line: String, body: Value) -> Outcome<Answer> {
        let sent = Sent {
            line: line.leak(),
            body,
            cookie: self.cookie.clone(),
            csrf: self.csrf.clone(),
        };
        send(&self.server.app, sent)
    }

    fn get(&self, path: &str) -> Outcome<Value> {
        Ok(self.send(format!("GET {path}"), Value::Null)?.body)
    }

    /// `asked` is a line such as `PUT /path`, and the version seen.
    fn change(&self, asked: (&str, u64), body: Value) -> Outcome<Answer> {
        let sent = Sent {
            line: asked.0.to_owned().leak(),
            body,
            cookie: self.cookie.clone(),
            csrf: self.csrf.clone(),
        };
        send_if_match(&self.server.app, sent, Some(asked.1))
    }

    fn post(&self, path: &str, body: Value) -> Outcome<Answer> {
        self.send(format!("POST {path}"), body)
    }

    /// A card of limit 50.00 closing on the 10th, a place, a tag and a purchase of 9.00 in 3
    /// installments on 2026-02-04.
    fn bought(&self) -> Outcome<()> {
        let card = json!({"id": CARD, "name": "Roxinho", "issuer": {"bankId": HER_INTER},
            "limit": {"minorUnits": 5_000}, "cycle": {"closingDay": 10, "dueDay": 17}});
        self.post("/cards", card)?;
        self.post("/places", json!({"id": PLACE, "name": "Loja"}))?;
        self.post("/tags", json!({"id": TAG, "name": "Roupas"}))?;
        let expense = json!({"id": EXPENSE, "value": {"minorUnits": 900}, "date": "2026-02-04",
            "paidFrom": {"type": "credit_card", "cardId": CARD,
                "installments": {"count": 3}},
            "placeId": PLACE, "tagIds": [TAG]});
        self.post("/expenses", expense)?;
        Ok(())
    }

    fn available(&self) -> Outcome<Value> {
        let card = self.get(&format!("/cards/{CARD}"))?;
        Ok(field(&card, "/availableLimit/minorUnits"))
    }

    fn statement(&self, closing: &str) -> Outcome<Value> {
        self.get(&format!("/cards/{CARD}/statements/{closing}"))
    }

    fn spent(&self, month: &str) -> Outcome<Value> {
        let found = self.get(&format!("/months/{month}"))?;
        Ok(field(&found, "/currencies/0/totals/expenses/minorUnits"))
    }
}

fn field(body: &Value, path: &str) -> Value {
    body.pointer(path).cloned().unwrap_or_default()
}

fn refund(minor_units: i64, rule: Option<&str>) -> Value {
    let mut body = json!({"id": REFUND, "expenseId": EXPENSE,
        "value": {"minorUnits": minor_units}, "date": "2026-02-05"});
    if let (Some(rule), Some(map)) = (rule, body.as_object_mut()) {
        map.insert("installmentRefund".to_owned(), json!(rule));
    }
    body
}

fn world() -> Outcome<(Server, ManualClock)> {
    let clock = ManualClock::new(Instant::from_unix_millis(NOW));
    let server = server_timed(Registration::Open, Arc::new(clock.clone()))?;
    Ok((server, clock))
}

/// The open statement's total and its first refund's id and credit, and February's spending.
fn after_refunding(her: &Signed<'_>) -> Outcome<Value> {
    let open = her.statement("2026-02-10")?;
    Ok(json!([
        field(&open, "/amounts/total/minorUnits"),
        field(&open, "/refunds/0/id"),
        field(&open, "/refunds/0/credit/minorUnits"),
        her.spent("2026-02")?,
    ]))
}

#[test]
fn a_refund_is_a_credit_that_frees_the_limit_and_corrects_the_month() {
    let (server, _) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.bought().unwrap();
    let made = her.post("/refunds", refund(500, None)).unwrap();
    assert_eq!(made.status, StatusCode::CREATED, "{:?}", made.body);
    assert_eq!(made.body["installmentRefund"], "credit");
    let statement = json!({"closingDate": "2026-02-10", "month": "2026-02"});
    assert_eq!(made.body["statement"], statement);
    assert_eq!(her.available().unwrap(), json!(4_600));
    let found = after_refunding(&her).unwrap();
    assert_eq!(found, json!([-200, REFUND, 500, 400]));
}

/// The totals of the two statements after the open one.
fn later_totals(her: &Signed<'_>) -> Outcome<[Value; 2]> {
    let second = her.statement("2026-03-10")?;
    let third = her.statement("2026-04-10")?;
    Ok([second, third].map(|found| field(&found, "/amounts/total/minorUnits")))
}

#[test]
fn a_card_default_rule_cancels_installments_and_a_void_restores_them() {
    let (server, _) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.bought().unwrap();
    let rule = json!({"installmentRefund": "cancel_last"});
    let line = format!("PUT /cards/{CARD}/installment-refund");
    let changed = her.change((&line, 1), rule).unwrap();
    assert_eq!(changed.body["installmentRefund"], "cancel_last");
    let made = her.post("/refunds", refund(400, None)).unwrap();
    assert_eq!(made.body["installmentRefund"], "cancel_last");
    assert_eq!(later_totals(&her).unwrap(), [json!(200), json!(0)]);
    let void = format!("PUT /refunds/{REFUND}/voided");
    let voided = her.change((&void, 1), Value::Null).unwrap();
    assert_eq!(voided.status, StatusCode::OK, "{:?}", voided.body);
    assert_eq!(later_totals(&her).unwrap(), [json!(300), json!(300)]);
}

#[test]
fn a_refund_and_its_purchase_keep_each_other_whole() {
    let (server, clock) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.bought().unwrap();
    let over = her.post("/refunds", refund(901, None)).unwrap();
    let status = StatusCode::UNPROCESSABLE_ENTITY;
    refused(&over, status, "refund_exceeds_purchase");
    her.post("/refunds", refund(100, None)).unwrap();
    let void = format!("PUT /expenses/{EXPENSE}/voided");
    let held = her.change((&void, 1), Value::Null).unwrap();
    refused(&held, status, "expense_refunded");
    clock.set(Instant::from_unix_millis(NOW + 5 * 86_400_000));
    let amend = json!({"value": {"minorUnits": 200}, "date": "2026-02-05"});
    let path = format!("PUT /refunds/{REFUND}");
    let closed = her.change((&path, 1), amend).unwrap();
    refused(&closed, status, "statement_closed");
}

#[test]
fn another_person_reads_and_refunds_nothing() {
    let (server, _) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.bought().unwrap();
    her.post("/refunds", refund(100, None)).unwrap();
    let him = signed(&server, HIM).unwrap();
    let path = format!("GET /refunds/{REFUND}");
    let read = him.send(path, Value::Null).unwrap();
    refused(&read, StatusCode::NOT_FOUND, "not_found");
    let mut body = refund(100, None);
    body["id"] = json!("0198c0de-0000-7000-8000-0000000000f2");
    let made = him.post("/refunds", body).unwrap();
    let status = StatusCode::UNPROCESSABLE_ENTITY;
    refused(&made, status, "unknown_expense");
}
