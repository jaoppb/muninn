//! Card statements through the API, on SQLite: view and pay.

use std::error::Error;
use std::sync::Arc;

use axum::http::StatusCode;
use muninn_core::calendar::Instant;
use muninn_shared::clock::ManualClock;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
mod actions;
#[cfg(test)]
mod months;
#[cfg(test)]
mod payments;
#[cfg(test)]
#[path = "../support/mod.rs"]
pub mod support;

use support::http::{Answer, Sent, send, send_if_match};
use support::server::{HER, HER_INTER, PASSWORD, Person, Server, server_timed};

type Outcome<T> = Result<T, Box<dyn Error>>;

const ACCOUNT: &str = "0198c0de-0000-7000-8000-0000000000a1";
const CARD: &str = "0198c0de-0000-7000-8000-0000000000d1";
const PLACE: &str = "0198c0de-0000-7000-8000-0000000000b1";
const EXPENSE: &str = "0198c0de-0000-7000-8000-0000000000e1";
const PAYMENT: &str = "0198c0de-0000-7000-8000-0000000000f1";

/// 2026-02-05, UTC: the statement closing on 2026-02-10 is open.
const NOW: i64 = 1_770_249_600_000;
const DAY: i64 = 86_400_000;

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

/// The values of `body` at each of the pointers.
fn picked<const N: usize>(body: &Value, paths: [&str; N]) -> [Value; N] {
    paths.map(|path| field(body, path))
}

fn statement_path(closing: &str) -> String {
    format!("/cards/{CARD}/statements/{closing}")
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

    fn get(&self, path: &str) -> Outcome<Answer> {
        self.send(format!("GET {path}"), Value::Null)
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

    /// An account holding 1000.00, a card closing on the 10th and due on the 17th, and a
    /// purchase of 98.00 on its February statement.
    fn furnished(&self) -> Outcome<()> {
        let account = json!({"id": ACCOUNT, "name": "Conta", "bankId": HER_INTER,
            "opening": {"balance": {"minorUnits": 100_000}, "date": "2026-01-01"}});
        self.post("/accounts", account)?;
        let card = json!({"id": CARD, "name": "Roxinho", "issuer": {"bankId": HER_INTER},
            "limit": {"minorUnits": 500_000}, "cycle": {"closingDay": 10, "dueDay": 17}});
        self.post("/cards", card)?;
        self.post("/places", json!({"id": PLACE, "name": "Feira"}))?;
        let expense = json!({"id": EXPENSE, "value": {"minorUnits": 9_800}, "date": "2026-02-01",
            "paidFrom": {"type": "credit_card", "cardId": CARD}, "placeId": PLACE, "note": "Pão"});
        self.post("/expenses", expense)?;
        Ok(())
    }

    /// Pays the statement closing on `asked.0`, seen at the version `asked.1`.
    fn pay(&self, asked: (&str, u64), body: Value) -> Outcome<Answer> {
        let line = format!("POST {}/payments", statement_path(asked.0));
        self.change((&line, asked.1), body)
    }

    fn value(&self, path: &str, pointer: &str) -> Outcome<Value> {
        Ok(field(&self.get(path)?.body, pointer))
    }
}

fn payment(amount: i64, carry: Option<i64>) -> Value {
    let money = |minor_units: i64| json!({"minorUnits": minor_units, "currency": "BRL"});
    json!({"id": PAYMENT, "accountId": ACCOUNT, "amount": money(amount), "date": "2026-02-12",
        "carry": carry.map(money)})
}

/// A server on 2026-02-12, when February's statement is closed.
fn world() -> Outcome<(Server, ManualClock)> {
    let clock = ManualClock::new(Instant::from_unix_millis(NOW));
    let server = server_timed(Registration::Open, Arc::new(clock.clone()))?;
    Ok((server, clock))
}

fn closed(clock: &ManualClock) {
    clock.set(Instant::from_unix_millis(NOW + 7 * DAY));
}

fn february_closed() -> Outcome<Server> {
    let (server, clock) = world()?;
    signed(&server, HER)?.furnished()?;
    closed(&clock);
    Ok(server)
}

fn signed_again(server: &Server) -> Outcome<Signed<'_>> {
    let cookie = server.sign_in(HER.email, PASSWORD)?.cookie();
    let csrf = server.csrf(&cookie)?;
    Ok(Signed {
        server,
        cookie,
        csrf,
    })
}

#[test]
fn the_statements_of_a_card_are_listed_latest_first() {
    let server = february_closed().unwrap();
    let her = signed_again(&server).unwrap();
    let list = her.get(&format!("/cards/{CARD}/statements")).unwrap().body;
    let found = picked(
        &list,
        [
            "/items/0/period/closingDate",
            "/items/1/period/closingDate",
            "/items/1/status",
            "/next",
        ],
    );
    let expected = [
        json!("2026-03-10"),
        json!("2026-02-10"),
        json!("closed"),
        Value::Null,
    ];
    assert_eq!(found, expected);
}

#[test]
fn a_statement_is_read_with_its_purchases() {
    let server = february_closed().unwrap();
    let her = signed_again(&server).unwrap();
    let found = her.get(&statement_path("2026-02-10")).unwrap().body;
    let paths = [
        "/dueDate",
        "/amounts/total/minorUnits",
        "/purchases/0/id",
        "/purchases/0/note",
        "/suggestedAccountId",
        "/version",
    ];
    // The 17th of February 2026 is Carnival Tuesday.
    let expected = [
        json!("2026-02-18"),
        json!(9_800),
        json!(EXPENSE),
        json!("Pão"),
        Value::Null,
        json!(1),
    ];
    assert_eq!(picked(&found, paths), expected);
}

const EXPENSES: &str = "/currencies/0/totals/expenses/minorUnits";

/// The limit left, the balance, and the month's expenses and end balance.
fn money_of(her: &Signed<'_>) -> Outcome<[Value; 4]> {
    let month = "/months/2026-02";
    Ok([
        her.value(&format!("/cards/{CARD}"), "/availableLimit/minorUnits")?,
        her.value(&format!("/accounts/{ACCOUNT}"), "/balance/minorUnits")?,
        her.value(month, EXPENSES)?,
        her.value(month, "/currencies/0/accounts/0/balances/end/minorUnits")?,
    ])
}

#[test]
fn a_payment_answers_the_paid_statement() {
    let server = february_closed().unwrap();
    let her = signed_again(&server).unwrap();
    let paid = her.pay(("2026-02-10", 1), payment(9_800, None)).unwrap();
    assert_eq!(paid.status, StatusCode::CREATED, "{:?}", paid.body);
    let paths = [
        "/status",
        "/payments/0/accountId",
        "/suggestedAccountId",
        "/version",
    ];
    let expected = [json!("paid"), json!(ACCOUNT), json!(ACCOUNT), json!(2)];
    assert_eq!(picked(&paid.body, paths), expected);
}

#[test]
fn paying_lowers_the_balance_and_frees_the_limit_but_is_no_expense() {
    let server = february_closed().unwrap();
    let her = signed_again(&server).unwrap();
    let [_, _, spent, _] = money_of(&her).unwrap();
    her.pay(("2026-02-10", 1), payment(9_800, None)).unwrap();
    let expected = [json!(500_000), json!(90_200), spent, json!(90_200)];
    assert_eq!(money_of(&her).unwrap(), expected);
}
