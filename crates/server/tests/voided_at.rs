//! `voidedAt` of every kind through the API, on SQLite: the time of the voiding, and the same
//! after a rebuild from the events alone, also from the events v0.1.0 stored.
//! v0.1.0 had no transfers and no refunds.

use std::error::Error;
use std::sync::Arc;

use muninn_core::Uuid;
use muninn_core::calendar::Instant;
use muninn_core::event_store::{
    Aggregate, Cause, EventContext, EventStream as _, ExpectedVersion, NonEmpty, StreamRef,
    StreamVersion, StreamWrite,
};
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_entries::domain::{Entry, EntryEvent, ExpenseKind, IncomeKind};
use muninn_shared::clock::ManualClock;
use muninn_shared::config::Registration;
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent};
use serde_json::{Value, json};

#[cfg(test)]
pub mod support;

use support::http::{Sent, send, send_if_match};
use support::server::{ANA_ID, HER, PASSWORD, Server, rebuild, server_in, server_timed};

type Outcome<T> = Result<T, Box<dyn Error>>;

/// 2026-03-10T12:30:05.007Z, when v0.1.0 voided everything.
const VOIDED: i64 = 1_773_145_805_007;
/// What the API answers for [`VOIDED`].
const WRITTEN: &str = "2026-03-10T12:30:05.007Z";

/// The record of a v0.1.0 event, written whatever the event given.
struct Stored {
    event_type: &'static str,
    json: &'static str,
}

impl<E> EventCodec<E> for Stored {
    fn encode(&self, _: &E) -> Result<EncodedEvent, Cause> {
        let json = self.json.as_bytes().to_vec();
        Ok(EncodedEvent::new(self.event_type, 1, json))
    }

    fn decode(&self, _: RecordedEvent<'_>) -> Result<E, Cause> {
        Err("only writes".into())
    }
}

/// One record of v0.1.0: what it registered and what voided it.
struct Old<E> {
    records: [Stored; 2],
    dummy: E,
}

/// Appends the two records to a new stream of Ana and answers its id.
fn stored<A>(server: &Server, old: Old<A::Event>) -> Outcome<A::Identity>
where
    A: Aggregate,
    A::Event: Clone,
    A::Identity: From<Uuid> + Copy,
{
    let store = support::store_in(&server.directory)?;
    let owner = UserId::from(ANA_ID.parse::<Uuid>()?);
    let stream_id = A::Identity::from(UuidV7Ids.next_uuid());
    let runtime = tokio::runtime::Runtime::new()?;
    let versions = [
        ExpectedVersion::NoStream,
        ExpectedVersion::Exact(StreamVersion::FIRST),
    ];
    for (record, expected) in old.records.into_iter().zip(versions) {
        let happened = Instant::from_unix_millis(VOIDED);
        let context = EventContext::new(owner, happened, UuidV7Ids.generate());
        let write = StreamWrite::new(expected, NonEmpty::new(old.dummy.clone()), context);
        let stream = store.events::<A, _>(record);
        runtime.block_on(stream.append(StreamRef::new(owner, stream_id), write))?;
    }
    Ok(stream_id)
}

fn expense(server: &Server) -> Outcome<String> {
    let registered = Stored {
        event_type: "entries.ExpenseRegistered",
        json: include_str!("fixtures/v0.1.0/entries.ExpenseRegistered.v1.json"),
    };
    let voided = Stored {
        event_type: "entries.ExpenseVoided",
        json: "{}",
    };
    let old = Old {
        records: [registered, voided],
        dummy: EntryEvent::Voided,
    };
    let id = stored::<Entry<ExpenseKind>>(server, old)?;
    Ok(format!("/expenses/{id}"))
}

fn income(server: &Server) -> Outcome<String> {
    let registered = Stored {
        event_type: "entries.IncomeRegistered",
        json: include_str!("fixtures/v0.1.0/entries.IncomeRegistered.v1.json"),
    };
    let voided = Stored {
        event_type: "entries.IncomeVoided",
        json: "{}",
    };
    let old = Old {
        records: [registered, voided],
        dummy: EntryEvent::Voided,
    };
    let id = stored::<Entry<IncomeKind>>(server, old)?;
    Ok(format!("/incomes/{id}"))
}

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

/// The records Ana makes before voiding.
fn creations() -> [(&'static str, Value); 10] {
    let money = json!({"minorUnits": 10_000, "currency": "BRL"});
    let small = json!({"minorUnits": 50});
    let opening = json!({"balance": money, "date": "2026-02-10"});
    let account = |id, name| json!({"id": id, "name": name, "bankId": BANK, "opening": opening});
    let card = json!({"id": CARD, "name": "Roxinho", "bankId": BANK, "limit": money,
        "closingDay": 3, "dueDay": 10});
    let expense = json!({"id": EXPENSE, "value": small, "date": "2026-03-01",
        "paidFrom": {"type": "account", "accountId": ACCOUNT}, "placeId": PLACE,
        "method": {"type": "pix"}});
    let income = json!({"id": INCOME, "value": small, "date": "2026-03-01",
        "accountId": ACCOUNT, "sourceId": SOURCE, "method": {"type": "ted"}});
    let transfer = json!({"id": TRANSFER, "value": small, "date": "2026-03-01",
        "sourceAccountId": ACCOUNT, "destinationAccountId": OTHER});
    let purchase = json!({"id": PURCHASE, "value": small, "date": "2026-03-09",
        "paidFrom": {"type": "credit_card", "cardId": CARD}, "placeId": PLACE});
    [
        ("/banks", json!({"id": BANK, "name": "Coop"})),
        ("/accounts", account(ACCOUNT, "Conta")),
        ("/accounts", account(OTHER, "Outra")),
        ("/cards", card),
        ("/places", json!({"id": PLACE, "name": "Feira"})),
        ("/sources", json!({"id": SOURCE, "name": "Trabalho"})),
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
    for (path, body) in creations().into_iter().chain([("/refunds", refund)]) {
        let answer = send(&server.app, sent(format!("POST {path}"), body))?;
        let created = answer.status.is_success();
        created
            .then_some(())
            .ok_or_else(|| format!("{path}: {answer:?}"))?;
    }
    let voided = RECORDS.iter().map(|(collection, id)| {
        let asked = sent(format!("PUT /{collection}/{id}/voided"), Value::Null);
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
    let paths = RECORDS.map(|(collection, id)| format!("/{collection}/{id}"));
    assert_eq!(voided_at(&again, &paths).unwrap(), vec![json!(WRITTEN); 4]);
}

#[test]
fn what_v0_1_0_voided_answers_when_after_a_rebuild() {
    let clock = ManualClock::new(Instant::from_unix_millis(VOIDED + 1));
    let server = server_timed(Registration::Open, Arc::new(clock)).unwrap();
    server.register(HER).unwrap();
    let paths = [expense(&server).unwrap(), income(&server).unwrap()];
    let directory = server.directory.clone();
    drop(server);
    rebuild(&directory).unwrap();
    let again = server_in(directory, Registration::Open).unwrap();
    assert_eq!(voided_at(&again, &paths).unwrap(), vec![json!(WRITTEN); 2]);
}
