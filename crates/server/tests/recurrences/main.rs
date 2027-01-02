//! Recurrences through the API, on SQLite.

use std::error::Error;
use std::sync::Arc;

use muninn_core::calendar::Instant;
use muninn_shared::clock::ManualClock;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
mod due;
#[cfg(test)]
mod lifecycle;
#[cfg(test)]
mod refusals;
#[cfg(test)]
#[path = "../support/mod.rs"]
pub mod support;

use support::http::{Answer, Sent, send, send_if_match};
use support::server::{HER, HER_INTER, PASSWORD, Person, Server, server_timed};

type Outcome<T> = Result<T, Box<dyn Error>>;

const ACCOUNT: &str = "0198c0de-0000-7000-8000-0000000000a1";
const PLACE: &str = "0198c0de-0000-7000-8000-0000000000b1";
const SOURCE: &str = "0198c0de-0000-7000-8000-0000000000b2";
const RENT: &str = "0198c0de-0000-7000-8000-0000000000e1";
const OTHER: &str = "0198c0de-0000-7000-8000-0000000000e2";

/// 2026-02-05T00:00Z, a Thursday.
const NOW: i64 = 1_770_249_600_000;

/// A signed-in person.
struct Signed<'server> {
    server: &'server Server,
    cookie: String,
    csrf: String,
}

/// A server standing on [`NOW`].
fn world() -> Outcome<Server> {
    let clock = ManualClock::new(Instant::from_unix_millis(NOW));
    server_timed(Registration::Open, Arc::new(clock))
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

/// Rent of 15.00 paid by pix every month on day 31, from 2026-01-31.
fn rent() -> Value {
    json!({"id": RENT, "start": "2026-01-31", "terms": spent(),
        "rule": {"type": "month", "every": 1, "day": 31}})
}

fn spent() -> Value {
    json!({"type": "expense", "value": {"minorUnits": 1_500}, "placeId": PLACE,
        "paidFrom": {"type": "account", "accountId": ACCOUNT, "method": {"type": "pix"}}})
}

/// The dates listed in `body`.
fn dated(body: &Value) -> Vec<String> {
    let items = body.get("items").and_then(Value::as_array);
    let items = items.into_iter().flatten();
    let dates = items.filter_map(|item| item.get("date").and_then(Value::as_str));
    dates.map(str::to_owned).collect()
}

impl Signed<'_> {
    fn sent(&self, line: String, body: Value) -> Sent {
        Sent {
            line: line.leak(),
            body,
            cookie: self.cookie.clone(),
            csrf: self.csrf.clone(),
        }
    }

    fn get(&self, path: &str) -> Outcome<Answer> {
        let sent = self.sent(format!("GET {path}"), Value::Null);
        send(&self.server.app, sent)
    }

    fn post(&self, path: &str, body: Value) -> Outcome<Answer> {
        send(&self.server.app, self.sent(format!("POST {path}"), body))
    }

    /// `asked` is a line such as `PUT /path`, and the version seen.
    fn change(&self, asked: (&str, u64), body: Value) -> Outcome<Answer> {
        let sent = self.sent(asked.0.to_owned(), body);
        send_if_match(&self.server.app, sent, Some(asked.1))
    }

    /// An account, a place and a source.
    fn furnished(&self) -> Outcome<()> {
        let account = json!({"id": ACCOUNT, "name": "Conta", "bankId": HER_INTER,
            "opening": {"balance": {"minorUnits": 10_000}, "date": "2026-02-01"}});
        self.post("/accounts", account)?;
        self.post("/places", json!({"id": PLACE, "name": "Casa"}))?;
        self.post("/sources", json!({"id": SOURCE, "name": "Trabalho"}))?;
        Ok(())
    }

    fn dates(&self, from: &str, until: &str) -> Outcome<Vec<String>> {
        let listed = self.get(&format!("/recurrences/{RENT}/dates?from={from}&to={until}"))?;
        Ok(dated(&listed.body))
    }
}

/// Ana with her records and the rent declared.
fn renting(server: &Server) -> Outcome<Signed<'_>> {
    let ana = signed(server, HER)?;
    ana.furnished()?;
    ana.post("/recurrences", rent())?;
    Ok(ana)
}
