//! One suite for the `EventStream` port, run against the in-memory and the SQLite adapter.

use super::support::{
    Counter, CounterEvent, Scratch, append, counters, expecting, run, stream, user, version,
};
use muninn_core::event_store::{
    AppendError, EventStream, ExpectedVersion, LoadError, StreamVersion,
};
use muninn_shared::store::events::MemoryEventStream;

const OPENED: [CounterEvent; 1] = [CounterEvent::Opened];
const COUNTED: [CounterEvent; 2] = [CounterEvent::Counted, CounterEvent::Counted];

type Conflict = Option<(ExpectedVersion, StreamVersion)>;

/// The expected and actual versions of a refusal for a conflict.
fn conflict(refused: &Result<StreamVersion, AppendError>) -> Conflict {
    match *refused {
        Err(AppendError::VersionConflict { expected, actual }) => Some((expected, actual)),
        _ => None,
    }
}

fn appended_events_load_in_order(adapter: &impl EventStream<Counter>) {
    let mine = stream(user());
    let first = append(adapter, expecting(mine, ExpectedVersion::NoStream), &OPENED)
        .unwrap()
        .unwrap();
    let second = append(
        adapter,
        expecting(mine, ExpectedVersion::Exact(first)),
        &COUNTED,
    )
    .unwrap()
    .unwrap();
    assert_eq!(second, version(3).unwrap());
    let loaded = run(adapter.load(mine)).unwrap().unwrap();
    assert_eq!(loaded.version(), second);
    let events: Vec<_> = loaded.into_events().into_iter().collect();
    assert_eq!(events, [&OPENED[..], &COUNTED[..]].concat());
}

fn a_version_conflict_names_both_versions(adapter: &impl EventStream<Counter>) {
    let mine = stream(user());
    append(adapter, expecting(mine, ExpectedVersion::NoStream), &OPENED)
        .unwrap()
        .unwrap();
    for expected in [
        ExpectedVersion::NoStream,
        ExpectedVersion::Exact(version(7).unwrap()),
    ] {
        let refused = append(adapter, expecting(mine, expected), &COUNTED).unwrap();
        assert_eq!(conflict(&refused), Some((expected, version(1).unwrap())));
    }
    assert_eq!(
        run(adapter.load(mine)).unwrap().unwrap().version(),
        version(1).unwrap()
    );
}

fn another_users_stream_is_not_found(adapter: &impl EventStream<Counter>) {
    let owner = user();
    let mine = stream(owner);
    append(adapter, expecting(mine, ExpectedVersion::NoStream), &OPENED)
        .unwrap()
        .unwrap();
    let theirs = muninn_core::event_store::StreamRef::new(user(), mine.aggregate_id());
    assert!(matches!(
        run(adapter.load(theirs)).unwrap(),
        Err(LoadError::NotFound)
    ));
    // Ownership is checked before the version, so a stranger learns nothing from either.
    for expected in [
        ExpectedVersion::NoStream,
        ExpectedVersion::Exact(version(9).unwrap()),
    ] {
        let refused = append(adapter, expecting(theirs, expected), &COUNTED).unwrap();
        assert!(matches!(refused, Err(AppendError::NotFound)), "{refused:?}");
    }
    assert_eq!(
        run(adapter.load(mine)).unwrap().unwrap().version(),
        version(1).unwrap()
    );
}

fn an_absent_stream_is_not_found(adapter: &impl EventStream<Counter>) {
    let absent = stream(user());
    assert!(matches!(
        run(adapter.load(absent)).unwrap(),
        Err(LoadError::NotFound)
    ));
    let expected = ExpectedVersion::Exact(version(1).unwrap());
    let refused = append(adapter, expecting(absent, expected), &COUNTED).unwrap();
    assert!(matches!(refused, Err(AppendError::NotFound)), "{refused:?}");
}

fn contract(adapter: &impl EventStream<Counter>) {
    appended_events_load_in_order(adapter);
    a_version_conflict_names_both_versions(adapter);
    another_users_stream_is_not_found(adapter);
    an_absent_stream_is_not_found(adapter);
}

#[test]
fn the_in_memory_adapter_keeps_the_contract() {
    contract(&MemoryEventStream::<Counter>::default());
}

#[test]
fn the_sqlite_adapter_keeps_the_contract() {
    let scratch = Scratch::new().unwrap();
    contract(&counters(&scratch.store().unwrap()));
}
