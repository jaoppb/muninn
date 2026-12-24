//! The month view through the API, on SQLite: it agrees with the account balances and survives a
//! rebuild by the binary.

use std::error::Error;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

use axum::http::StatusCode;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
pub mod support;

use support::http::{Answer, Sent, send};
use support::server::{HER, HER_INTER, HIM, PASSWORD, Person, Server, refused, server, server_in};

type Outcome<T> = Result<T, Box<dyn Error>>;

const ACCOUNT: &str = "0198c0de-0000-7000-8000-0000000000a1";
const DOLLARS: &str = "0198c0de-0000-7000-8000-0000000000a2";
const SOURCE: &str = "0198c0de-0000-7000-8000-0000000000b1";
const PLACE: &str = "0198c0de-0000-7000-8000-0000000000b2";
const TAG: &str = "0198c0de-0000-7000-8000-0000000000c1";
const FIRST: &str = "0198c0de-0000-7000-8000-0000000000e1";
const SECOND: &str = "0198c0de-0000-7000-8000-0000000000e2";

/// A signed-in person.
struct Signed<'server> {
    server: &'server Server,
    cookie: String,
    csrf: String,
}

fn session(server: &Server, person: Person) -> Outcome<Signed<'_>> {
    let cookie = server.sign_in(person.email, PASSWORD)?.cookie();
    let csrf = server.csrf(&cookie)?;
    Ok(Signed {
        server,
        cookie,
        csrf,
    })
}

fn signed(server: &Server, person: Person) -> Outcome<Signed<'_>> {
    server.register(person)?;
    session(server, person)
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

    /// Posts a body that must be accepted.
    fn post(&self, path: &str, body: Value) -> Outcome<()> {
        let answer = self.send(format!("POST {path}"), body)?;
        let accepted = answer.status.is_success();
        accepted
            .then_some(())
            .ok_or_else(|| format!("{path}: {answer:?}").into())
    }

    fn open(&self, account: &str, currency: &str) -> Outcome<()> {
        let balance = json!({"minorUnits": 10_000, "currency": currency});
        let body = json!({"id": account, "name": currency, "bankId": HER_INTER,
            "opening": {"balance": balance, "date": "2026-02-10"}});
        self.post("/accounts", body)
    }

    /// A BRL account holding 100.00 since 2026-02-10, a USD one, a source, a place and a tag.
    fn furnished(&self) -> Outcome<()> {
        self.open(ACCOUNT, "BRL")?;
        self.open(DOLLARS, "USD")?;
        self.post("/sources", json!({"id": SOURCE, "name": "Work"}))?;
        self.post("/places", json!({"id": PLACE, "name": "Market"}))?;
        self.post("/tags", json!({"id": TAG, "name": "Food"}))
    }

    /// An expense of the dollar account in dollars, or else of the other one.
    fn spend(&self, (entry, account): (&str, &str), spent: (i64, &str)) -> Outcome<()> {
        let body = expense((entry, account), spent);
        self.post("/expenses", body)
    }

    fn earn(&self, entry: &str, (minor_units, date): (i64, &str)) -> Outcome<()> {
        let body = json!({"id": entry, "value": {"minorUnits": minor_units}, "date": date,
            "accountId": ACCOUNT, "sourceId": SOURCE,
            "method": {"type": "pix"}});
        self.post("/incomes", body)
    }

    /// The balance of each account as the `accounts` slice answers it.
    fn balances(&self) -> Outcome<Vec<Value>> {
        let paths = [ACCOUNT, DOLLARS].map(|account| format!("/accounts/{account}"));
        let accounts = paths.map(|path| self.get(&path));
        accounts
            .into_iter()
            .map(|found| Ok(found?.pointer("/balance").cloned().unwrap_or_default()))
            .collect()
    }

    /// A field of each account of a month, BRL first.
    fn each(&self, month: &str, field: &str) -> Outcome<Vec<Value>> {
        let body = self.get(&format!("/months/{month}"))?;
        let path = format!("/accounts/0/{field}");
        let sections = body.pointer("/currencies").and_then(Value::as_array);
        let sections = sections.ok_or_else(|| format!("{body}"))?;
        Ok(sections
            .iter()
            .map(|section| section.pointer(&path).cloned().unwrap_or_default())
            .collect())
    }
}

fn expense((entry, account): (&str, &str), (minor_units, date): (i64, &str)) -> Value {
    let currency = if account == DOLLARS { "USD" } else { "BRL" };
    let value = json!({"minorUnits": minor_units, "currency": currency});
    json!({"id": entry, "value": value, "date": date,
        "paidFrom": {"type": "account", "accountId": account},
        "placeId": PLACE, "tagIds": [TAG],
        "method": {"type": "pix"}})
}

fn brl(minor_units: i64) -> Value {
    json!({"minorUnits": minor_units, "currency": "BRL"})
}

fn usd(minor_units: i64) -> Value {
    json!({"minorUnits": minor_units, "currency": "USD"})
}

/// Two expenses around the opening date and an income, all up to February.
fn record_february(her: &Signed<'_>) -> Outcome<()> {
    her.furnished()?;
    her.spend((FIRST, ACCOUNT), (500, "2026-02-09"))?;
    her.spend((SECOND, ACCOUNT), (700, "2026-02-10"))?;
    her.earn(FIRST, (2_000, "2026-02-28"))
}

fn record_march(her: &Signed<'_>) -> Outcome<()> {
    let third = "0198c0de-0000-7000-8000-0000000000e3";
    her.spend((third, DOLLARS), (25, "2026-03-31"))?;
    her.earn(SECOND, (40, "2026-03-01"))
}

/// What a month answered, and what it must answer.
type Check = (Vec<Value>, Vec<Value>);

/// Records February, then March, comparing each end of month with the accounts slice.
fn agreement(her: &Signed<'_>) -> Outcome<Vec<Check>> {
    record_february(her)?;
    let february = her.each("2026-02", "end")?;
    let held = (february.clone(), vec![brl(11_300), usd(10_000)]);
    let then = (february.clone(), her.balances()?);
    record_march(her)?;
    let now = (her.each("2026-03", "end")?, her.balances()?);
    let carried = (her.each("2026-03", "start")?, february.clone());
    let kept = (her.each("2026-02", "end")?, february);
    Ok(vec![held, then, now, carried, kept])
}

fn assert_agrees(checks: Vec<Check>) {
    for (found, expected) in checks {
        assert_eq!(found, expected);
    }
}

#[test]
fn month_balances_are_the_account_balances() {
    let server = server(Registration::Open).unwrap();
    let her = signed(&server, HER).unwrap();
    assert_agrees(agreement(&her).unwrap());
    let void = format!("/expenses/{SECOND}/void");
    her.post(&void, json!({"version": 1})).unwrap();
    let ends = her.each("2026-03", "end").unwrap();
    assert_eq!(ends, her.balances().unwrap());
    assert_eq!(her.each("2026-02", "end").unwrap()[0], brl(12_000));
}

fn march() -> Value {
    json!({"month": "2026-03", "currencies": [{
        "currency": "BRL", "income": brl(40), "expenses": brl(0), "net": brl(40),
        "tags": [], "untagged": {"income": brl(40), "expenses": brl(0)}, "tagsOverlap": false,
        "accounts": [{"id": ACCOUNT, "name": "BRL", "icon": null, "archived": false, "income": brl(40),
            "expenses": brl(0), "start": brl(11_300), "end": brl(11_340)}]
    }, {
        "currency": "USD", "income": usd(0), "expenses": usd(25), "net": usd(-25),
        "tags": [{"id": TAG, "name": "Food", "icon": null, "archived": false, "income": usd(0),
            "expenses": usd(25)}],
        "untagged": {"income": usd(0), "expenses": usd(0)}, "tagsOverlap": false,
        "accounts": [{"id": DOLLARS, "name": "USD", "icon": null, "archived": false, "income": usd(0),
            "expenses": usd(25), "start": usd(10_000), "end": usd(9_975)}]
    }]})
}

fn rebuild(directory: &Path) -> io::Result<Output> {
    Command::new(env!("CARGO_BIN_EXE_muninn"))
        .args(["read-models", "rebuild", "reports.months"])
        .env_clear()
        .env("MUNINN_DATABASE_PATH", directory.join("muninn.db"))
        .env("MUNINN_MASTER_KEY_FILE", directory.join("master.key"))
        .env("MUNINN_PUBLIC_URL", "http://localhost")
        .output()
}

#[test]
fn a_month_has_one_section_per_currency_and_a_rebuild_keeps_it() {
    let first = server(Registration::Open).unwrap();
    let her = signed(&first, HER).unwrap();
    assert_agrees(agreement(&her).unwrap());
    assert_eq!(her.get("/months/2026-03").unwrap(), march());
    let directory = first.directory.clone();
    drop(first);
    let done = rebuild(&directory).unwrap();
    assert!(done.status.success(), "{done:?}");
    let again = server_in(directory, Registration::Open).unwrap();
    let her = session(&again, HER).unwrap();
    assert_eq!(her.get("/months/2026-03").unwrap(), march());
}

#[test]
fn a_person_sees_only_their_own_month_and_a_month_must_be_written_right() {
    let server = server(Registration::Open).unwrap();
    let her = signed(&server, HER).unwrap();
    assert_agrees(agreement(&her).unwrap());
    let him = signed(&server, HIM).unwrap();
    let empty = json!({"month": "2026-03", "currencies": []});
    assert_eq!(him.get("/months/2026-03").unwrap(), empty);
    for wrong in ["2026-13", "2026-3", "2026-03-01", "march"] {
        let line = format!("GET /months/{wrong}");
        let answer = her.send(line, Value::Null).unwrap();
        refused(&answer, StatusCode::BAD_REQUEST, "invalid_request");
    }
    let nobody = server.with_cookie("GET /months/2026-03", "").unwrap();
    refused(&nobody, StatusCode::UNAUTHORIZED, "unauthenticated");
}
