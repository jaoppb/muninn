//! Paying the open statement through the API, on SQLite.

use std::error::Error;
use std::sync::Arc;

use axum::http::StatusCode;
use muninn_core::calendar::Instant;
use muninn_shared::clock::ManualClock;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
#[path = "../support/mod.rs"]
pub mod support;
#[cfg(test)]
mod surplus;

use support::http::{Answer, Sent, send, send_if_match};
use support::server::{HER, HER_INTER, HIM, PASSWORD, Person, Server, refused, server_timed};

type Outcome<T> = Result<T, Box<dyn Error>>;

const ACCOUNT: &str = "0198c0de-0000-7000-8000-0000000000a1";
const CARD: &str = "0198c0de-0000-7000-8000-0000000000d1";
const PLACE: &str = "0198c0de-0000-7000-8000-0000000000b1";
const EXPENSE: &str = "0198c0de-0000-7000-8000-0000000000e1";
const REFUND: &str = "0198c0de-0000-7000-8000-0000000000c1";
const FIRST: &str = "0198c0de-0000-7000-8000-0000000000f1";
const SECOND: &str = "0198c0de-0000-7000-8000-0000000000f2";

/// 2026-02-05, UTC: the statement closing on 2026-02-10 is open.
const NOW: i64 = 1_770_249_600_000;
const OPEN: &str = "2026-02-10";
const NEXT: &str = "2026-03-10";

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

fn field(body: &Value, path: &str) -> Value {
    body.pointer(path).cloned().unwrap_or_default()
}

fn statement_path(closing: &str) -> String {
    format!("/cards/{CARD}/statements/{closing}")
}

/// A payment made by someone who saw no event on the card's statements yet.
fn payment(payment_id: &str, amount: i64, date: &str) -> Value {
    json!({"id": payment_id, "accountId": ACCOUNT, "date": date,
        "amount": {"minorUnits": amount, "currency": "BRL"}})
}

fn expense(value: i64) -> Value {
    json!({"id": EXPENSE, "value": {"minorUnits": value}, "date": "2026-02-01",
        "paidFrom": {"type": "credit_card", "cardId": CARD}, "placeId": PLACE})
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

    fn value(&self, path: &str, pointer: &str) -> Outcome<Value> {
        let found = self.send(format!("GET {path}"), Value::Null)?;
        Ok(field(&found.body, pointer))
    }

    /// An account holding 1000.00, a card closing on the 10th and a purchase of 100.00 on its
    /// February statement.
    fn furnished(&self) -> Outcome<()> {
        let account = json!({"id": ACCOUNT, "name": "Conta", "bankId": HER_INTER,
            "opening": {"balance": {"minorUnits": 100_000}, "date": "2026-01-01"}});
        self.post("/accounts", account)?;
        let card = json!({"id": CARD, "name": "Roxinho", "bankId": HER_INTER,
            "limit": {"minorUnits": 500_000}, "closingDay": 10, "dueDay": 17});
        self.post("/cards", card)?;
        self.post("/places", json!({"id": PLACE, "name": "Feira"}))?;
        self.post("/expenses", expense(10_000))?;
        Ok(())
    }

    /// Pays the statement closing on `asked.0`, seen at the version `asked.1`.
    fn pay(&self, asked: (&str, u64), body: Value) -> Outcome<Answer> {
        let line = format!("POST {}/payments", statement_path(asked.0));
        self.change((&line, asked.1), body)
    }

    /// The total, paid, outstanding, carried credit and status of a statement.
    fn sums(&self, closing: &str) -> Outcome<Value> {
        let path = statement_path(closing);
        let found = self.send(format!("GET {path}"), Value::Null)?.body;
        Ok(json!([
            field(&found, "/total/minorUnits"),
            field(&found, "/paid/minorUnits"),
            field(&found, "/outstanding/minorUnits"),
            field(&found, "/carriedCredit/minorUnits"),
            field(&found, "/status"),
        ]))
    }

    /// The limit left, the balance and February's expenses.
    fn money(&self) -> Outcome<Value> {
        Ok(json!([
            self.value(&format!("/cards/{CARD}"), "/availableLimit/minorUnits")?,
            self.value(&format!("/accounts/{ACCOUNT}"), "/balance/minorUnits")?,
            self.value("/months/2026-02", "/currencies/0/expenses/minorUnits")?,
        ]))
    }
}

struct World {
    server: Server,
    clock: ManualClock,
}

fn world() -> Outcome<World> {
    let clock = ManualClock::new(Instant::from_unix_millis(NOW));
    let server = server_timed(Registration::Open, Arc::new(clock.clone()))?;
    Ok(World { server, clock })
}

/// Seven days later, February's statement is closed.
fn close(clock: &ManualClock) {
    clock.set(Instant::from_unix_millis(NOW + 7 * 86_400_000));
}

/// Her, having paid the whole 100.00 of the open statement.
fn prepaid(server: &Server) -> Outcome<Signed<'_>> {
    let her = signed(server, HER)?;
    her.furnished()?;
    let paid = her.pay((OPEN, 1), payment(FIRST, 10_000, "2026-02-05"))?;
    let done = paid.status == StatusCode::CREATED;
    done.then_some(()).ok_or_else(|| format!("{paid:?}"))?;
    Ok(her)
}

#[test]
fn an_early_payment_frees_the_limit_and_lowers_what_is_due_but_is_no_expense() {
    let World { server, clock } = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    assert_eq!(her.money().unwrap(), json!([490_000, 100_000, 10_000]));
    let paid = her.pay((OPEN, 1), payment(FIRST, 3_000, "2026-02-05"));
    assert_eq!(paid.unwrap().status, StatusCode::CREATED);
    assert_eq!(her.money().unwrap(), json!([493_000, 97_000, 10_000]));
    let open = json!([10_000, 3_000, 7_000, 0, "open"]);
    assert_eq!(her.sums(OPEN).unwrap(), open);
    close(&clock);
    let closed = json!([10_000, 3_000, 7_000, 0, "partly_paid"]);
    assert_eq!(her.sums(OPEN).unwrap(), closed);
}

#[test]
fn the_month_counts_an_early_payment_as_it_leaves_the_account() {
    let World { server, .. } = world().unwrap();
    let her = prepaid(&server).unwrap();
    let month = "/months/2026-02";
    let found = [
        "/currencies/0/leftAccounts/total/minorUnits",
        "/currencies/0/statementsDue/0/outstanding/minorUnits",
        "/currencies/0/statementsDue/0/status",
    ]
    .map(|pointer| her.value(month, pointer).unwrap());
    assert_eq!(found, [json!(10_000), json!(0), json!("open")]);
}

#[test]
fn an_early_payment_is_recorded_after_closing_with_its_earlier_date() {
    let World { server, clock } = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    close(&clock);
    let paid = her.pay((OPEN, 1), payment(FIRST, 10_000, "2026-02-03"));
    let paid = paid.unwrap();
    assert_eq!(paid.status, StatusCode::CREATED, "{:?}", paid.body);
    assert_eq!(paid.body["payments"][0]["date"], "2026-02-03");
    assert_eq!(paid.body["status"], "paid");
}

#[test]
fn an_early_payment_outside_the_rules_names_what_is_wrong() {
    let World { server, .. } = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    let unprocessable = StatusCode::UNPROCESSABLE_ENTITY;
    let tomorrow = her.pay((OPEN, 1), payment(FIRST, 100, "2026-02-06"));
    refused(
        &tomorrow.unwrap(),
        unprocessable,
        "payment_date_outside_statement",
    );
    let mut carried = payment(FIRST, 100, "2026-02-05");
    carried["carry"] = json!({"minorUnits": 9_900, "currency": "BRL"});
    let carried = her.pay((OPEN, 1), carried).unwrap();
    refused(&carried, unprocessable, "carry_before_closing");
    let later = her.pay((NEXT, 1), payment(FIRST, 100, "2026-02-05"));
    refused(&later.unwrap(), unprocessable, "statement_open");
}

#[test]
fn another_person_pays_no_open_statement_and_voids_no_early_payment() {
    let World { server, .. } = world().unwrap();
    let her = prepaid(&server).unwrap();
    let him = signed(&server, HIM).unwrap();
    let paid = him.pay((OPEN, 1), payment(SECOND, 100, "2026-02-05"));
    refused(&paid.unwrap(), StatusCode::NOT_FOUND, "not_found");
    let payment_path = format!("{}/payments/{FIRST}", statement_path(OPEN));
    let line = format!("PUT {payment_path}/voided");
    let voided = him.change((&line, 2), Value::Null).unwrap();
    refused(&voided, StatusCode::NOT_FOUND, "not_found");
    let kept = json!([10_000, 10_000, 0, 0, "open"]);
    assert_eq!(her.sums(OPEN).unwrap(), kept);
}
