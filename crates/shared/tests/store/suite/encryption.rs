//! Payload encryption: unreadable without the key, bound to its row, gone with a destroyed key.

use std::num::NonZeroU32;

use super::support::{
    Counter, CounterEvent, Outcome, Scratch, append, counters, expecting, run, stream, user,
};
use muninn_core::event_store::{
    AppendError, EventStream as _, ExpectedVersion, LoadError, StreamRef,
};
use muninn_shared::store::events::{StoredEvent, StoredPayload};
use muninn_shared::store::{MasterKeyError, OpenError, Store};

const OPENED: [CounterEvent; 1] = [CounterEvent::Opened];

fn log(store: &Store, after: u64, limit: u32) -> Outcome<Vec<StoredEvent>> {
    let limit = NonZeroU32::new(limit).ok_or("no limit")?;
    Ok(run(store.log().read_from(after, limit))??)
}

fn opened(store: &Store, mine: StreamRef<Counter>) {
    let appended = append(
        &counters(store),
        expecting(mine, ExpectedVersion::NoStream),
        &OPENED,
    );
    appended.unwrap().unwrap();
}

#[test]
fn a_stored_payload_is_not_readable_without_the_master_key() {
    let scratch = Scratch::new().unwrap();
    let store = scratch.store().unwrap();
    let mine = stream(user());
    opened(&store, mine);
    let raw = scratch.raw().unwrap();
    let payload: Vec<u8> = raw
        .query_row("SELECT payload FROM events", [], |row| row.get(0))
        .unwrap();
    assert!(!payload.windows(6).any(|window| window == b"opened"));
    drop((store, raw));
    scratch.write_key(&[9; 32]).unwrap();
    let reopened = scratch.open().unwrap();
    assert!(matches!(
        reopened,
        Err(OpenError::MasterKey(MasterKeyError::Wrong(_)))
    ));
}

#[test]
fn a_payload_moved_to_another_row_does_not_open() {
    let scratch = Scratch::new().unwrap();
    let store = scratch.store().unwrap();
    let mine = stream(user());
    opened(&store, mine);
    let copy = "INSERT INTO events (event_id, stream_type, stream_id, version, event_type,
            schema_version, payload_scheme, payload, owner_id, actor_id, occurred_at,
            recorded_at, correlation_id)
        SELECT '01890000-0000-7000-8000-000000000000', stream_type, stream_id, 2, event_type,
            schema_version, payload_scheme, payload, owner_id, actor_id, occurred_at,
            recorded_at, correlation_id FROM events";
    scratch.raw().unwrap().execute(copy, []).unwrap();
    let loaded = run(counters(&store).load(mine)).unwrap();
    assert!(
        matches!(loaded, Err(LoadError::Undecodable(_))),
        "{loaded:?}"
    );
    assert!(
        run(store.log().read_from(1, NonZeroU32::MIN))
            .unwrap()
            .is_err()
    );
}

#[test]
fn an_unknown_payload_scheme_is_undecodable() {
    let scratch = Scratch::new().unwrap();
    let store = scratch.store().unwrap();
    let mine = stream(user());
    opened(&store, mine);
    let raw = scratch.raw().unwrap();
    raw.execute_batch("DROP TRIGGER events_reject_update; UPDATE events SET payload_scheme = 2;")
        .unwrap();
    let loaded = run(counters(&store).load(mine)).unwrap();
    assert!(
        matches!(loaded, Err(LoadError::Undecodable(_))),
        "{loaded:?}"
    );
}

/// A store with one event in each of two users' streams, the first user's key then destroyed.
fn one_destroyed(scratch: &Scratch) -> (Store, [StreamRef<Counter>; 2]) {
    let store = scratch.store().unwrap();
    let streams = [stream(user()), stream(user())];
    for mine in streams {
        opened(&store, mine);
    }
    let destroyed = run(store.destroy_user_key(streams[0].owner()));
    destroyed.unwrap().unwrap();
    (store, streams)
}

#[test]
fn a_destroyed_key_fails_every_stream_of_its_owner_only() {
    let scratch = Scratch::new().unwrap();
    let (store, [gone, kept]) = one_destroyed(&scratch);
    let adapter = counters(&store);
    let loaded = run(adapter.load(gone)).unwrap();
    assert!(matches!(loaded, Err(LoadError::KeyDestroyed)), "{loaded:?}");
    for target in [gone, stream(gone.owner())] {
        let refused = append(
            &adapter,
            expecting(target, ExpectedVersion::NoStream),
            &OPENED,
        )
        .unwrap();
        assert!(
            matches!(refused, Err(AppendError::KeyDestroyed)),
            "{refused:?}"
        );
    }
    assert!(run(adapter.load(kept)).unwrap().is_ok());
}

#[test]
fn the_log_marks_the_events_of_a_destroyed_key() {
    let scratch = Scratch::new().unwrap();
    let (store, _streams) = one_destroyed(&scratch);
    let events = log(&store, 0, 10).unwrap();
    let payloads: Vec<_> = events.iter().map(StoredEvent::payload).collect();
    let kept = StoredPayload::Json(b"\"opened\"".to_vec());
    assert_eq!(payloads, [&StoredPayload::KeyDestroyed, &kept]);
}

#[test]
fn a_destroyed_key_leaves_a_tombstone_and_no_wrapped_key() {
    let scratch = Scratch::new().unwrap();
    let store = scratch.store().unwrap();
    let never_wrote = user();
    run(store.destroy_user_key(never_wrote)).unwrap().unwrap();
    run(store.destroy_user_key(never_wrote)).unwrap().unwrap();
    let query = "SELECT COUNT(*) FROM user_keys
                 WHERE wrapped_key IS NULL AND destroyed_at IS NOT NULL";
    let tombstones: i64 = scratch
        .raw()
        .unwrap()
        .query_row(query, [], |row| row.get(0))
        .unwrap();
    assert_eq!(tombstones, 1);
}

#[test]
fn a_missing_key_without_a_tombstone_is_an_error() {
    let scratch = Scratch::new().unwrap();
    let store = scratch.store().unwrap();
    let mine = stream(user());
    opened(&store, mine);
    let raw = scratch.raw().unwrap();
    raw.execute_batch("DROP TRIGGER user_keys_reject_delete; DELETE FROM user_keys;")
        .unwrap();
    let loaded = run(counters(&store).load(mine)).unwrap();
    assert!(matches!(loaded, Err(LoadError::Storage(_))), "{loaded:?}");
    assert!(
        run(store.log().read_from(0, NonZeroU32::MIN))
            .unwrap()
            .is_err()
    );
}

#[test]
fn the_log_yields_envelopes_in_order_after_a_sequence() {
    let scratch = Scratch::new().unwrap();
    let store = scratch.store().unwrap();
    let mine = stream(user());
    let events = [
        CounterEvent::Opened,
        CounterEvent::Counted,
        CounterEvent::Counted,
    ];
    append(
        &counters(&store),
        expecting(mine, ExpectedVersion::NoStream),
        &events,
    )
    .unwrap()
    .unwrap();
    let read = log(&store, 1, 1).unwrap();
    assert_eq!(read.len(), 1);
    assert_second_of(&read[0], mine);
    assert_eq!(log(&store, 3, 10).unwrap(), []);
}

fn assert_second_of(event: &StoredEvent, mine: StreamRef<Counter>) {
    let envelope = event.envelope();
    let position = (
        envelope.header().sequence(),
        envelope.stream().version().get().get(),
    );
    assert_eq!(position, (2, 2));
    let names = [
        envelope.stream().stream_type(),
        envelope.kind().event_type(),
    ];
    assert_eq!(names, ["test.counter", "test.Counted"]);
    let users = [envelope.stream().owner(), envelope.context().actor()];
    assert_eq!(users, [mine.owner(); 2]);
    assert_eq!(envelope.context().occurred_at().unix_millis(), 5);
}
