//! Card purchases in installments through the API, on SQLite.

use std::error::Error;
use std::sync::Arc;

use axum::http::StatusCode;
use muninn_core::calendar::Instant;
use muninn_shared::clock::ManualClock;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
pub mod support;

use support::http::{Answer, Sent, send, send_if_match};
use support::server::{HER, HER_INTER, HIM, PASSWORD, Person, Server, refused, server_timed};

type Outcome<T> = Result<T, Box<dyn Error>>;

const ACCOUNT: &str = "0198c0de-0000-7000-8000-0000000000a1";
const CARD: &str = "0198c0de-0000-7000-8000-0000000000d1";
const PLACE: &str = "0198c0de-0000-7000-8000-0000000000b1";
const TAG: &str = "0198c0de-0000-7000-8000-0000000000c1";
const EXPENSE: &str = "0198c0de-0000-7000-8000-0000000000e1";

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

    fn post(&self, path: &str, body: Value) -> Outcome<Answer> {
        self.send(format!("POST {path}"), body)
    }

    /// An account holding 100.00, a card of limit 50.00 closing on the 10th, a place and a tag.
    fn furnished(&self) -> Outcome<()> {
        let account = json!({"id": ACCOUNT, "name": "Conta", "institution": "Inter",
            "opening": {"balance": {"minorUnits": 10_000}, "date": "2026-01-01"}});
        self.post("/accounts", account)?;
        let card = json!({"id": CARD, "name": "Roxinho", "issuer": {"bankId": HER_INTER},
            "limit": {"minorUnits": 5_000}, "cycle": {"closingDay": 10, "dueDay": 17}});
        self.post("/cards", card)?;
        self.post("/places", json!({"id": PLACE, "name": "Feira"}))?;
        self.post("/tags", json!({"id": TAG, "name": "Casa"}))?;
        Ok(())
    }

    fn available(&self) -> Outcome<Value> {
        let card = self.get(&format!("/cards/{CARD}"))?;
        Ok(field(&card, "/availableLimit/minorUnits"))
    }

    fn month(&self, month: &str) -> Outcome<Value> {
        let found = self.get(&format!("/months/{month}"))?;
        Ok(field(&found, "/currencies/0"))
    }

    fn line(&self, closing: &str) -> Outcome<Value> {
        let found = self.get(&format!("/cards/{CARD}/statements/{closing}"))?;
        Ok(field(&found, "/purchases/0"))
    }
}

fn field(body: &Value, path: &str) -> Value {
    body.pointer(path).cloned().unwrap_or_default()
}

fn on_card(minor_units: i64, date: &str) -> Value {
    json!({"id": EXPENSE, "value": {"minorUnits": minor_units}, "date": date,
        "paidFrom": {"type": "credit_card", "cardId": CARD}, "placeId": PLACE, "tagIds": [TAG]})
}

fn world() -> Outcome<(Server, ManualClock)> {
    let clock = ManualClock::new(Instant::from_unix_millis(NOW));
    let server = server_timed(Registration::Open, Arc::new(clock.clone()))?;
    Ok((server, clock))
}

/// 1.00 on the card in `count` installments.
fn split(count: u64, date: &str) -> Value {
    json!({"id": EXPENSE, "value": {"minorUnits": 100}, "date": date,
        "paidFrom": {"type": "credit_card", "cardId": CARD,
            "installments": {"count": count}},
        "placeId": PLACE, "tagIds": [TAG]})
}

/// She with a card and a purchase in 3 installments on 2026-02-09.
fn bought(her: &Signed<'_>) -> Outcome<Answer> {
    her.furnished()?;
    her.post("/expenses", split(3, "2026-02-09"))
}

#[test]
fn each_statement_shows_its_installment() {
    let (server, _) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    let made = bought(&her).unwrap();
    assert_eq!(made.status, StatusCode::CREATED, "{:?}", made.body);
    let installments = json!({"count": 3, "cancelledAfter": null});
    assert_eq!(made.body["paidFrom"]["installments"], installments);
    assert_eq!(her.available().unwrap(), json!(4_900));
    let first = her.line("2026-02-10").unwrap();
    assert_eq!(first["installment"], json!({"number": 1, "of": 3}));
    assert_eq!(first["amount"]["minorUnits"], 34);
    let third = her.line("2026-04-10").unwrap();
    assert_eq!(third["installment"], json!({"number": 3, "of": 3}));
}

#[test]
fn the_month_shows_the_purchase_and_what_is_due_apart() {
    let (server, _) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    bought(&her).unwrap();
    let first = her.month("2026-02").unwrap();
    assert_eq!(first["totals"]["expenses"]["minorUnits"], 100);
    assert_eq!(first["cardDue"]["total"]["minorUnits"], 34);
    let later = her.month("2026-03").unwrap();
    assert_eq!(later["totals"]["expenses"]["minorUnits"], 0);
    assert_eq!(later["cardDue"]["cards"][0]["card"]["id"], CARD);
    assert_eq!(later["cardDue"]["cards"][0]["amount"]["minorUnits"], 33);
    assert_eq!(later["cardDue"]["byTag"]["tags"][0]["tag"]["id"], TAG);
}

#[test]
fn a_void_after_a_closing_keeps_the_billed_installments() {
    let (server, clock) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    her.post("/expenses", split(3, "2026-02-09")).unwrap();
    clock.set(Instant::from_unix_millis(NOW + 5 * 86_400_000));
    let void = format!("PUT /expenses/{EXPENSE}/voided");
    let left = her.change((&void, 1), Value::Null).unwrap();
    assert_eq!(left.status, StatusCode::OK, "{:?}", left.body);
    assert_eq!(left.body["voidedAt"], Value::Null);
    assert_eq!(left.body["value"]["minorUnits"], 34);
    assert_eq!(left.body["paidFrom"]["installments"]["cancelledAfter"], 1);
    assert_eq!(her.available().unwrap(), json!(4_966));
    assert_eq!(
        her.month("2026-02").unwrap()["totals"]["expenses"]["minorUnits"],
        34
    );
    let again = her.change((&void, 2), Value::Null).unwrap();
    let status = StatusCode::UNPROCESSABLE_ENTITY;
    refused(&again, status, "statement_closed");
}

#[test]
fn installments_are_from_one_to_twenty_four_and_never_zero() {
    let (server, _) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    for count in [0, 25] {
        let answer = her.post("/expenses", split(count, "2026-02-09")).unwrap();
        refused(&answer, StatusCode::BAD_REQUEST, "invalid_request");
    }
    let mut tiny = split(24, "2026-02-09");
    tiny["value"]["minorUnits"] = json!(23);
    let answer = her.post("/expenses", tiny).unwrap();
    let status = StatusCode::UNPROCESSABLE_ENTITY;
    refused(&answer, status, "invalid_amount");
    let mut account = on_card(100, "2026-02-09");
    account["paidFrom"] = json!({"type": "account", "accountId": ACCOUNT,
        "method": {"type": "pix"}, "installments": {"count": 2}});
    let answer = her.post("/expenses", account).unwrap();
    refused(&answer, StatusCode::BAD_REQUEST, "field_not_accepted");
}

#[test]
fn another_person_sees_no_installment_and_nothing_due() {
    let (server, _) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    her.post("/expenses", split(3, "2026-02-09")).unwrap();
    let him = signed(&server, HIM).unwrap();
    assert_eq!(him.month("2026-03").unwrap(), Value::Null);
    let statement = format!("GET /cards/{CARD}/statements/2026-02-10");
    let answer = him.send(statement, Value::Null).unwrap();
    refused(&answer, StatusCode::NOT_FOUND, "not_found");
    let void = format!("PUT /expenses/{EXPENSE}/voided");
    let answer = him.change((&void, 1), Value::Null).unwrap();
    refused(&answer, StatusCode::NOT_FOUND, "not_found");
}
