//! `rebuild`: reset and replay in one transaction.

use muninn_core::event_store::ExpectedVersion;
use muninn_core::ids::UserId;
use muninn_shared::store::Store;
use muninn_shared::store::read_models::{ReadModelError, Rebuilt, Selection};

use super::models::{ALL_EVENTS, SECOND, Tally, open, recorded, started, tally};
use super::support::{
    CounterEvent, Outcome, Scratch, append, counters, expecting, run, stream, user,
};

const NONE: [&str; 0] = [];

fn write(store: &Store, owner: UserId, count: usize) {
    let target = expecting(stream(owner), ExpectedVersion::NoStream);
    let events = vec![CounterEvent::Counted; count];
    append(&counters(store), target, &events).unwrap().unwrap();
}

type Ran = Outcome<Result<Rebuilt, ReadModelError>>;

fn rebuild(store: &Store, selection: &Selection) -> Ran {
    run(store.rebuild(selection))
}

/// A store whose second read model refuses, and whose first has a new revision.
fn refusing_second(scratch: &Scratch) -> Outcome<Store> {
    let first = Tally {
        revision: 2,
        ..ALL_EVENTS
    };
    let refusing = Tally {
        refuses: Some("test.Counted"),
        ..SECOND
    };
    open(scratch, &[first, refusing])
}

#[test]
fn a_rebuilt_read_model_equals_the_incrementally_built_one() {
    let scratch = Scratch::new().unwrap();
    let store = started(&scratch, &[ALL_EVENTS, SECOND]).unwrap();
    // More than one batch of the replay.
    write(&store, user(), 600);
    write(&store, user(), 3);
    let (built, rows) = (tally(&scratch).unwrap(), recorded(&scratch).unwrap());
    let stale = "UPDATE tally SET record = X'00'; DELETE FROM read_models";
    scratch.raw().unwrap().execute_batch(stale).unwrap();
    let rebuilt = rebuild(&store, &Selection::All).unwrap().unwrap();
    assert_eq!(rebuilt.names(), ["test.all", "test.second"]);
    assert_eq!(rebuilt.replayed(), 603);
    assert_eq!(tally(&scratch).unwrap(), built);
    assert_eq!(recorded(&scratch).unwrap(), rows);
}

#[test]
fn a_rebuild_of_a_new_revision_is_no_longer_behind() {
    let scratch = Scratch::new().unwrap();
    write(&started(&scratch, &[ALL_EVENTS]).unwrap(), user(), 2);
    let newer = Tally {
        revision: 2,
        ..ALL_EVENTS
    };
    let store = open(&scratch, &[newer]).unwrap();
    rebuild(&store, &Selection::All).unwrap().unwrap();
    assert_eq!(run(store.behind_read_models()).unwrap().unwrap(), NONE);
}

#[test]
fn a_rebuild_skips_the_events_of_a_user_whose_key_was_destroyed() {
    let scratch = Scratch::new().unwrap();
    let store = started(&scratch, &[ALL_EVENTS]).unwrap();
    let (gone, kept) = (user(), user());
    write(&store, gone, 2);
    write(&store, kept, 1);
    run(store.destroy_user_key(gone)).unwrap().unwrap();
    let rebuilt = rebuild(&store, &Selection::All).unwrap().unwrap();
    assert_eq!(rebuilt.replayed(), 1);
    let left = tally(&scratch).unwrap();
    assert_eq!(left.len(), 1);
    assert!(left[0].contains("Integer(3)"), "{left:?}");
    assert_eq!(run(store.behind_read_models()).unwrap().unwrap(), NONE);
}

#[test]
fn a_rebuild_of_all_that_fails_changes_nothing() {
    let scratch = Scratch::new().unwrap();
    write(
        &started(&scratch, &[ALL_EVENTS, SECOND]).unwrap(),
        user(),
        2,
    );
    let (built, rows) = (tally(&scratch).unwrap(), recorded(&scratch).unwrap());
    let store = refusing_second(&scratch).unwrap();
    let failed = rebuild(&store, &Selection::All).unwrap();
    assert!(
        matches!(
            failed,
            Err(ReadModelError::Model {
                name: "test.second",
                ..
            })
        ),
        "{failed:?}"
    );
    assert_eq!(tally(&scratch).unwrap(), built);
    assert_eq!(recorded(&scratch).unwrap(), rows);
}

#[test]
fn a_named_rebuild_touches_only_that_read_model_and_an_unknown_name_lists_them() {
    let scratch = Scratch::new().unwrap();
    let store = started(&scratch, &[ALL_EVENTS, SECOND]).unwrap();
    write(&store, user(), 1);
    scratch
        .raw()
        .unwrap()
        .execute("DELETE FROM tally", [])
        .unwrap();
    let named = Selection::Named("test.second".into());
    assert_eq!(
        rebuild(&store, &named).unwrap().unwrap().names(),
        ["test.second"]
    );
    assert_eq!(tally(&scratch).unwrap().len(), 1);
    let unknown = rebuild(&store, &Selection::Named("nope".into())).unwrap();
    let message = unknown.unwrap_err().to_string();
    assert!(message.contains("test.all, test.second"), "{message}");
}
