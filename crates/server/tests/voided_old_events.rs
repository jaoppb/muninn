//! What v0.1.0 voided answers when, once the read models are rebuilt from the events it stored.
//! Transfers and refunds came after it.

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

use support::http::{Sent, send};
use support::rebuild::rebuild;
use support::server::{ANA_ID, HER, PASSWORD, Server, server_in, server_timed};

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
    let made = stored::<Entry<ExpenseKind>>(server, old)?;
    Ok(format!("/expenses/{made}"))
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
    let made = stored::<Entry<IncomeKind>>(server, old)?;
    Ok(format!("/incomes/{made}"))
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
