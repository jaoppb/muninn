//! One suite for an append over several streams, run against the in-memory and the SQLite store.

use muninn_core::event_store::{
    AppendError, AtomicAppend, AtomicError, AtomicWrite, EventStream, ExpectedVersion, Guard,
    LoadError, Part, StreamRef, StreamVersion,
};
use muninn_shared::store::events::MemoryStore;

use super::support::{
    Counter, CounterEvent, Scratch, append, counters, expecting, run, stream, user, version, write,
};

const OPENED: [CounterEvent; 1] = [CounterEvent::Opened];
const COUNTED: [CounterEvent; 1] = [CounterEvent::Counted];

/// A store and its adapter for the counters.
struct Pair<S, E> {
    store: S,
    counters: E,
}

impl<S: AtomicAppend, E: EventStream<Counter>> Pair<S, E> {
    fn opened(&self) -> StreamRef<Counter> {
        let mine = stream(user());
        let target = expecting(mine, ExpectedVersion::NoStream);
        append(&self.counters, target, &OPENED).unwrap().unwrap();
        mine
    }

    fn version(&self, stream: StreamRef<Counter>) -> Option<StreamVersion> {
        match run(self.counters.load(stream)).unwrap() {
            Ok(loaded) => Some(loaded.version()),
            Err(LoadError::NotFound) => None,
            Err(other) => panic!("{other:?}"),
        }
    }

    /// A part adding `COUNTED` to the stream at its version, or `OPENED` to one yet to exist.
    fn part(&self, stream: StreamRef<Counter>) -> Part {
        let found = self.version(stream);
        let events = found.map_or(&OPENED, |_| &COUNTED);
        let expected = found.map_or(ExpectedVersion::NoStream, ExpectedVersion::Exact);
        let staged = write(stream, expected, events).unwrap();
        self.counters.stage(stream, staged).unwrap()
    }

    fn counting(&self, streams: &[StreamRef<Counter>]) -> AtomicWrite {
        let mut parts = streams.iter().map(|&stream| self.part(stream));
        AtomicWrite::new(parts.next().unwrap()).and(parts)
    }

    fn every_part_is_written_together(&self) {
        let (first, second) = (self.opened(), stream(user()));
        run(self.store.append(self.counting(&[first, second])))
            .unwrap()
            .unwrap();
        assert_eq!(self.version(first), Some(version(2).unwrap()));
        assert_eq!(self.version(second), Some(version(1).unwrap()));
    }

    fn a_refused_second_part_leaves_the_first_stream_unchanged(&self) {
        let (first, second) = (self.opened(), self.opened());
        let write = self.counting(&[first, second]);
        // Someone else writes the second stream first.
        run(self.store.append(self.counting(&[second])))
            .unwrap()
            .unwrap();
        let refused = run(self.store.append(write)).unwrap();
        let conflict = matches!(
            &refused,
            Err(AtomicError::Part { index, error: AppendError::VersionConflict { .. } })
                if index.get() == 1
        );
        assert!(conflict, "{refused:?}");
        assert_eq!(self.version(first), Some(version(1).unwrap()));
        assert_eq!(self.version(second), Some(version(2).unwrap()));
    }

    fn a_moved_guard_refuses_every_part(&self) {
        let (written, relied_on) = (self.opened(), self.opened());
        let guard = Guard::held_at(relied_on, version(1).unwrap());
        let held = self.counting(&[written]).guarded([guard]);
        run(self.store.append(held)).unwrap().unwrap();
        assert_eq!(self.version(relied_on), Some(version(1).unwrap()));
        run(self.store.append(self.counting(&[relied_on])))
            .unwrap()
            .unwrap();
        let moved = self.counting(&[written]).guarded([guard]);
        let refused = run(self.store.append(moved)).unwrap();
        let conflict = matches!(
            &refused,
            Err(AtomicError::Guard { guard: named, error: AppendError::VersionConflict { .. } })
                if *named == guard
        );
        assert!(conflict, "{refused:?}");
        assert_eq!(self.version(written), Some(version(2).unwrap()));
    }

    fn finds_nothing_at(&self, written: StreamRef<Counter>, guard: Guard) {
        let write = self.counting(&[written]).guarded([guard]);
        let refused = run(self.store.append(write)).unwrap();
        let missing = AtomicError::Guard {
            guard,
            error: AppendError::NotFound,
        };
        assert_eq!(
            format!("{refused:?}"),
            format!("{:?}", Err::<(), _>(missing))
        );
    }

    fn a_guard_on_another_users_stream_is_not_found(&self) {
        let (written, theirs) = (self.opened(), self.opened());
        let stranger: StreamRef<Counter> = StreamRef::new(written.owner(), theirs.aggregate_id());
        self.finds_nothing_at(written, Guard::held_at(stranger, version(1).unwrap()));
        self.finds_nothing_at(written, Guard::held_at(stream(user()), version(1).unwrap()));
        assert_eq!(self.version(written), Some(version(1).unwrap()));
    }

    fn two_parts_for_one_stream_are_refused(&self) {
        let mine = self.opened();
        let write = self.counting(&[mine, mine]);
        let refused = run(self.store.append(write)).unwrap();
        assert!(
            matches!(refused, Err(AtomicError::Storage(_))),
            "{refused:?}"
        );
        assert_eq!(self.version(mine), Some(version(1).unwrap()));
    }

    fn contract(&self) {
        self.every_part_is_written_together();
        self.a_refused_second_part_leaves_the_first_stream_unchanged();
        self.a_moved_guard_refuses_every_part();
        self.a_guard_on_another_users_stream_is_not_found();
        self.two_parts_for_one_stream_are_refused();
    }
}

#[test]
fn the_in_memory_store_keeps_the_atomic_contract() {
    let store = MemoryStore::default();
    let counters = store.events::<Counter>();
    Pair { store, counters }.contract();
}

#[test]
fn the_sqlite_store_keeps_the_atomic_contract() {
    let store = Scratch::new().unwrap().store().unwrap();
    let counters = counters(&store);
    Pair { store, counters }.contract();
}

#[test]
fn a_part_of_another_store_is_refused() {
    let (memory, sqlite) = (
        MemoryStore::default(),
        Scratch::new().unwrap().store().unwrap(),
    );
    let mine = stream(user());
    let staged = write(mine, ExpectedVersion::NoStream, &OPENED).unwrap();
    let part = memory.events::<Counter>().stage(mine, staged).unwrap();
    let refused = run(sqlite.append(AtomicWrite::new(part))).unwrap();
    assert!(
        matches!(refused, Err(AtomicError::Storage(_))),
        "{refused:?}"
    );
}
