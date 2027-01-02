//! Each person's day, through the API, on SQLite.

use std::error::Error;
use std::sync::Arc;

use axum::http::StatusCode;
use muninn_core::calendar::Instant;
use muninn_shared::clock::ManualClock;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
mod api;
#[cfg(test)]
mod changes;
#[cfg(test)]
mod defaults;
#[cfg(test)]
mod midnight;
#[cfg(test)]
#[path = "../support/mod.rs"]
pub mod support;

use support::http::{Answer, Sent, send, send_if_match};
use support::server::{BIA_ID, HER, PASSWORD, Person, Server, server_timed};

type Outcome<T> = Result<T, Box<dyn Error>>;

const CARD: &str = "0198c0de-0000-7000-8000-0000000000d1";
const PLACE: &str = "0198c0de-0000-7000-8000-0000000000b1";
const TAG: &str = "0198c0de-0000-7000-8000-0000000000c1";
const EXPENSE: &str = "0198c0de-0000-7000-8000-0000000000e1";
const REFUND: &str = "0198c0de-0000-7000-8000-0000000000f1";
const LATER_REFUND: &str = "0198c0de-0000-7000-8000-0000000000f2";
const TOKYO: &str = "Asia/Tokyo";
const SAO_PAULO: &str = "America/Sao_Paulo";

const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;
/// 2026-02-05T00:00Z: every statement of the card is still open.
const NOW: i64 = 1_770_249_600_000;
/// 2026-02-10T00:00Z, the day the first statement closes.
const FEB_10: i64 = NOW + 5 * DAY;
/// When 2026-02-10 begins in Tokyo and in São Paulo.
const IN_TOKYO: i64 = FEB_10 - 9 * HOUR;
const IN_SAO_PAULO: i64 = FEB_10 + 3 * HOUR;

const fn instant_of(millis: i64) -> Instant {
    Instant::from_unix_millis(millis)
}

/// A server standing on [`NOW`], and its clock.
fn world() -> Outcome<(Server, ManualClock)> {
    let clock = ManualClock::new(instant_of(NOW));
    let server = server_timed(Registration::Open, Arc::new(clock.clone()))?;
    Ok((server, clock))
}

fn field(body: &Value, path: &str) -> Value {
    body.pointer(path).cloned().unwrap_or_default()
}

/// The id of the Inter among `banks`.
fn inter(banks: &Value) -> Value {
    let banks = banks.pointer("/items").and_then(Value::as_array);
    let mut banks = banks.into_iter().flatten();
    let found = banks.find(|bank| bank["name"] == "Inter");
    found.map_or(Value::Null, |bank| bank["id"].clone())
}

/// `named`, or its twin for the second person, as ids name one thing for everyone.
fn own_of(person: Person, named: &str) -> String {
    if person.user_id == BIA_ID {
        named.replace("-0000000000", "-0000000001")
    } else {
        named.to_owned()
    }
}

/// A person who has registered.
struct Signed<'server> {
    server: &'server Server,
    person: Person,
    cookie: String,
    csrf: String,
}

fn signed(server: &Server, person: Person) -> Outcome<Signed<'_>> {
    server.register(person)?;
    back(server, person)
}

/// Signs `person` in again: sessions end as the clock moves on.
fn back(server: &Server, person: Person) -> Outcome<Signed<'_>> {
    let cookie = server.sign_in(person.email, PASSWORD)?.cookie();
    let csrf = server.csrf(&cookie)?;
    Ok(Signed {
        server,
        person,
        cookie,
        csrf,
    })
}

impl Signed<'_> {
    fn again(&mut self) -> Outcome<()> {
        let fresh = back(self.server, self.person)?;
        self.cookie = fresh.cookie;
        self.csrf = fresh.csrf;
        Ok(())
    }

    fn own(&self, named: &str) -> String {
        own_of(self.person, named)
    }

    fn sent(&self, line: String, body: Value) -> Sent {
        Sent {
            line: line.leak(),
            body,
            cookie: self.cookie.clone(),
            csrf: self.csrf.clone(),
        }
    }

    fn get(&self, path: &str) -> Outcome<Value> {
        let sent = self.sent(format!("GET {path}"), Value::Null);
        Ok(send(&self.server.app, sent)?.body)
    }

    fn post(&self, path: &str, body: Value) -> Outcome<Answer> {
        send(&self.server.app, self.sent(format!("POST {path}"), body))
    }

    /// `asked` is a line such as `PUT /path`, and the version seen.
    fn change(&self, asked: (&str, u64), body: Value) -> Outcome<Answer> {
        let sent = self.sent(asked.0.to_owned(), body);
        send_if_match(&self.server.app, sent, Some(asked.1))
    }

    /// Chooses `zone`, having seen the choice at `version`.
    fn choose(&self, zone: &str, version: u64) -> Outcome<()> {
        let asked = ("PUT /preferences/time-zone", version);
        let answer = self.change(asked, json!({"zone": zone}))?;
        let chosen = answer.status == StatusCode::OK;
        Ok(chosen.then_some(()).ok_or_else(|| format!("{answer:?}"))?)
    }

    fn bank(&self) -> Outcome<Value> {
        Ok(inter(&self.get("/banks")?))
    }

    /// A card closing on the 10th and due on the 17th, and a purchase of 9.00 in 3 installments
    /// on 2026-02-04: one in each of the statements of February, March and April.
    fn bought(&self) -> Outcome<()> {
        let card = json!({"id": self.own(CARD), "name": "Roxinho",
            "issuer": {"bankId": self.bank()?}, "limit": {"minorUnits": 5_000},
            "cycle": {"closingDay": 10, "dueDay": 17}});
        self.made("/cards", card)?;
        self.made("/places", json!({"id": self.own(PLACE), "name": "Loja"}))?;
        self.made("/tags", json!({"id": self.own(TAG), "name": "Roupas"}))?;
        let paid = json!({"type": "credit_card", "cardId": self.own(CARD),
            "installments": {"count": 3}});
        let expense = json!({"id": self.own(EXPENSE), "value": {"minorUnits": 900},
            "date": "2026-02-04", "paidFrom": paid, "placeId": self.own(PLACE),
            "tagIds": [self.own(TAG)]});
        self.made("/expenses", expense)
    }

    fn made(&self, path: &str, body: Value) -> Outcome<()> {
        let answer = self.post(path, body)?;
        let created = answer.status == StatusCode::CREATED;
        Ok(created
            .then_some(())
            .ok_or_else(|| format!("{path}: {answer:?}"))?)
    }

    fn statement(&self, closing: &str) -> Outcome<Value> {
        self.get(&format!("/cards/{}/statements/{closing}", self.own(CARD)))
    }

    /// Whether the statement closing on `closing` is still open.
    fn open(&self, closing: &str) -> Outcome<bool> {
        let status = field(&self.statement(closing)?, "/status");
        let status = status
            .as_str()
            .ok_or_else(|| format!("no statement {closing}"))?;
        Ok(status == "open")
    }

    /// The card's statements, newest first: closing date and status.
    fn statements(&self) -> Outcome<Vec<(Value, Value)>> {
        let list = self.get(&format!("/cards/{}/statements", self.own(CARD)))?;
        let items = list.pointer("/items").and_then(Value::as_array);
        let items = items.into_iter().flatten();
        let seen = |item| (field(item, "/period/closingDate"), field(item, "/status"));
        Ok(items.map(seen).collect())
    }

    /// The statement due in `month`, as the month view tells it: closing date, status and total.
    fn due(&self, month: &str) -> Outcome<[Value; 3]> {
        let found = self.get(&format!("/months/{month}"))?;
        let due = field(&found, "/currencies/0/statementsDue/0");
        let paths = [
            "/period/closingDate",
            "/status",
            "/amounts/total/minorUnits",
        ];
        Ok(paths.map(|path| field(&due, path)))
    }

    /// The same three, as the statement itself tells them.
    fn told(&self, closing: &str) -> Outcome<[Value; 3]> {
        let found = self.statement(closing)?;
        let paths = [
            "/period/closingDate",
            "/status",
            "/amounts/total/minorUnits",
        ];
        Ok(paths.map(|path| field(&found, path)))
    }

    /// Refunds `minor_units` of the purchase, and answers the statement it fell in.
    fn refund(&self, refunded: &str, minor_units: i64) -> Outcome<Value> {
        let body = json!({"id": refunded, "expenseId": self.own(EXPENSE),
            "value": {"minorUnits": minor_units}, "date": "2026-02-05"});
        let made = self.post("/refunds", body)?;
        Ok(field(&made.body, "/statement/closingDate"))
    }

    /// Makes the card close on the 20th and fall due on the 27th.
    fn close_on_the_20th(&self) -> Outcome<()> {
        let card = json!({"name": "Roxinho", "issuer": {"bankId": self.bank()?},
            "limit": {"minorUnits": 5_000, "currency": "BRL"},
            "cycle": {"closingDay": 20, "dueDay": 27}});
        let line = format!("PUT /cards/{}/details", self.own(CARD));
        let edited = self.change((&line, 1), card)?;
        let done = edited.status == StatusCode::OK;
        Ok(done.then_some(()).ok_or_else(|| format!("{edited:?}"))?)
    }
}

/// Ana, who has made the purchase.
fn buyer(server: &Server) -> Outcome<Signed<'_>> {
    let her = signed(server, HER)?;
    her.bought()?;
    Ok(her)
}
