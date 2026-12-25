//! `archivedAt` of every kind through the API, on SQLite: the time of the archiving, `null` again
//! once unarchived, and the same after a rebuild from the events alone.

use std::error::Error;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use muninn_core::calendar::Instant;
use muninn_shared::clock::ManualClock;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
pub mod support;

use support::http::{Answer, Sent, send, send_if_match};
use support::server::{HER, PASSWORD, Server, server_in, server_timed};

type Outcome<T> = Result<T, Box<dyn Error>>;

const ACCOUNT: &str = "0198c0de-0000-7000-8000-0000000000a1";
const BANK: &str = "0198c0de-0000-7000-8000-0000000000b1";
const CARD: &str = "0198c0de-0000-7000-8000-0000000000c1";
const PLACE: &str = "0198c0de-0000-7000-8000-0000000000f1";
const SOURCE: &str = "0198c0de-0000-7000-8000-0000000000d1";
const TAG: &str = "0198c0de-0000-7000-8000-000000000071";
const EXPENSE: &str = "0198c0de-0000-7000-8000-0000000000e1";

/// 2026-03-10T12:30:05.007Z, when everything is archived.
const ARCHIVED: i64 = 1_773_145_805_007;
/// What the API answers for [`ARCHIVED`].
const WRITTEN: &str = "2026-03-10T12:30:05.007Z";

/// Every kind that is archived, the bank last so that the card and account can be made first.
const RECORDS: [(&str, &str); 6] = [
    ("accounts", ACCOUNT),
    ("cards", CARD),
    ("places", PLACE),
    ("sources", SOURCE),
    ("tags", TAG),
    ("banks", BANK),
];

struct Signed<'server> {
    server: &'server Server,
    cookie: String,
    csrf: String,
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

    fn post(&self, path: &str, body: Value) -> Outcome<Value> {
        let answer = self.send(format!("POST {path}"), body)?;
        let accepted = answer.status.is_success();
        accepted
            .then_some(answer.body.clone())
            .ok_or_else(|| format!("{path}: {answer:?}").into())
    }

    /// Every record as the API answers it now.
    fn records(&self) -> Outcome<Vec<Value>> {
        let paths = RECORDS.map(|(collection, record)| format!("/{collection}/{record}"));
        paths.iter().map(|path| self.get(path)).collect()
    }

    fn month(&self) -> Outcome<Value> {
        self.get("/months/2026-03")
    }
}

fn session(server: &Server) -> Outcome<Signed<'_>> {
    let cookie = server.sign_in(HER.email, PASSWORD)?.cookie();
    let csrf = server.csrf(&cookie)?;
    Ok(Signed {
        server,
        cookie,
        csrf,
    })
}

/// One record of each kind.
fn furnish(her: &Signed<'_>) -> Outcome<()> {
    let money = json!({"minorUnits": 10_000, "currency": "BRL"});
    her.post("/banks", json!({"id": BANK, "name": "Coop"}))?;
    let opening = json!({"balance": money, "date": "2026-02-10"});
    let account = json!({"id": ACCOUNT, "name": "Conta", "bankId": BANK, "opening": opening});
    her.post("/accounts", account)?;
    let card = json!({"id": CARD, "name": "Roxinho", "bankId": BANK, "limit": money,
        "closingDay": 3, "dueDay": 10});
    her.post("/cards", card)?;
    for (collection, record) in [("places", PLACE), ("sources", SOURCE), ("tags", TAG)] {
        her.post(
            &format!("/{collection}"),
            json!({"id": record, "name": "Mine"}),
        )?;
    }
    let expense = json!({"id": EXPENSE, "value": {"minorUnits": 50}, "date": "2026-03-01",
        "paidFrom": {"type": "credit_card", "cardId": CARD}, "placeId": PLACE,
        "tagIds": [TAG]});
    her.post("/expenses", expense)?;
    Ok(())
}

/// Sends `action` to the archived state of every record, which is at its version.
fn act(her: &Signed<'_>, records: &[(&str, &str)], action: (&str, u64)) -> Outcome<Vec<Value>> {
    let (method, version) = action;
    let answers = records.iter().map(|(collection, record)| {
        let line = format!("{method} /{collection}/{record}/archived");
        let answer = her.change((&line, version), Value::Null)?;
        let accepted = answer.status.is_success();
        let refused = || format!("{line}: {answer:?}").into();
        accepted.then(|| answer.body.clone()).ok_or_else(refused)
    });
    answers.collect()
}

/// What stands for a field an answer lacks.
fn absent() -> Value {
    json!("absent")
}

fn dates(records: &[Value]) -> Vec<Value> {
    let dated = |record: &Value| record.get("archivedAt").cloned().unwrap_or_else(absent);
    records.iter().map(dated).collect()
}

/// The `archivedAt` of the account, tag, card and card's bank rows of March.
fn month_dates(month: &Value) -> Vec<Value> {
    let paths = [
        "accounts/0",
        "tags/0",
        "byCard/0",
        "byCard/0/bank",
        "statementsDue/0",
        "statementsDue/0/bank",
    ];
    let dated = paths.map(|path| format!("/currencies/0/{path}/archivedAt"));
    let found = dated.map(|path| month.pointer(&path).cloned());
    found.map(|date| date.unwrap_or_else(absent)).to_vec()
}

fn rebuild(directory: &Path) -> Outcome<()> {
    let done = Command::new(env!("CARGO_BIN_EXE_muninn"))
        .args(["read-models", "rebuild", "--all"])
        .env_clear()
        .env("MUNINN_DATABASE_PATH", directory.join("muninn.db"))
        .env("MUNINN_MASTER_KEY_FILE", directory.join("master.key"))
        .env("MUNINN_PUBLIC_URL", "http://localhost")
        .output()?;
    let success = done.status.success();
    Ok(success.then_some(()).ok_or_else(|| format!("{done:?}"))?)
}

/// What the records and the month answer after a rebuild, on the database of `server`.
fn rebuilt(server: Server) -> Outcome<(Vec<Value>, Value)> {
    let directory = server.directory.clone();
    drop(server);
    rebuild(&directory)?;
    let again = server_in(directory, Registration::Open)?;
    let her = session(&again)?;
    Ok((her.records()?, her.month()?))
}

#[test]
fn every_kind_answers_when_it_was_archived_and_a_rebuild_keeps_it() {
    let clock = ManualClock::new(Instant::from_unix_millis(ARCHIVED - 1));
    let server = server_timed(Registration::Open, Arc::new(clock.clone())).unwrap();
    server.register(HER).unwrap();
    let her = session(&server).unwrap();
    furnish(&her).unwrap();
    assert_eq!(dates(&her.records().unwrap()), vec![Value::Null; 6]);
    clock.set(Instant::from_unix_millis(ARCHIVED));
    let archived = act(&her, &RECORDS, ("PUT", 1)).unwrap();
    assert_eq!(dates(&archived), vec![json!(WRITTEN); 6]);
    let records = her.records().unwrap();
    assert_eq!(records[0]["bank"]["archivedAt"], WRITTEN);
    assert_eq!(records[1]["bank"]["archivedAt"], WRITTEN);
    let month = her.month().unwrap();
    assert_eq!(month_dates(&month), vec![json!(WRITTEN); 6], "{month}");
    assert_eq!(rebuilt(server).unwrap(), (records, month));
}

#[test]
fn unarchiving_clears_the_date_and_a_rebuild_keeps_it_cleared() {
    let clock = ManualClock::new(Instant::from_unix_millis(ARCHIVED));
    let server = server_timed(Registration::Open, Arc::new(clock)).unwrap();
    server.register(HER).unwrap();
    let her = session(&server).unwrap();
    furnish(&her).unwrap();
    // Accounts and cards are archived for good.
    let back = RECORDS.get(2..).unwrap();
    act(&her, back, ("PUT", 1)).unwrap();
    let restored = act(&her, back, ("DELETE", 2)).unwrap();
    assert_eq!(dates(&restored), vec![Value::Null; 4]);
    let records = her.records().unwrap();
    assert_eq!(dates(&records), vec![Value::Null; 6]);
    assert_eq!(records[0]["bank"]["archivedAt"], Value::Null);
    assert_eq!(rebuilt(server).unwrap().0, records);
}
