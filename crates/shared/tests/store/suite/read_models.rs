//! Read models inside the append and at start-up (`docs/event-store.md`, Read models).

use muninn_core::event_store::{AppendError, ExpectedVersion};
use muninn_shared::store::Store;
use muninn_shared::store::read_models::ReadModels;

use super::models::{ALL_EVENTS, SECOND, Tally, open, recorded, rows, started, tally};
use super::support::{
    CounterEvent, Outcome, Scratch, append, counters, expecting, run, stream, user,
};

const NONE: [String; 0] = [];

const EVENTS: [CounterEvent; 2] = [CounterEvent::Opened, CounterEvent::Counted];

fn open_one(store: &Store) -> Outcome<Result<(), AppendError>> {
    let target = expecting(stream(user()), ExpectedVersion::NoStream);
    Ok(append(&counters(store), target, &EVENTS)?.map(drop))
}

fn row(name: &str, revision: u32, last: u32) -> String {
    format!("[Text(\"{name}\"), Integer({revision}), Integer({last})]")
}

#[test]
fn a_fresh_database_gets_a_row_for_every_registered_read_model() {
    let scratch = Scratch::new().unwrap();
    started(&scratch, &[ALL_EVENTS, SECOND]).unwrap();
    let expected = [row("test.all", 1, 0), row("test.second", 1, 0)];
    assert_eq!(recorded(&scratch).unwrap(), expected);
}

#[test]
fn an_append_applies_each_read_model_and_advances_every_row() {
    let scratch = Scratch::new().unwrap();
    let store = started(&scratch, &[ALL_EVENTS, SECOND]).unwrap();
    open_one(&store).unwrap().unwrap();
    assert_eq!(tally(&scratch).unwrap().len(), 4);
    let expected = [row("test.all", 1, 2), row("test.second", 1, 2)];
    assert_eq!(recorded(&scratch).unwrap(), expected);
}

#[test]
fn a_failing_read_model_rolls_back_the_append() {
    let scratch = Scratch::new().unwrap();
    let refusing = Tally {
        refuses: Some("test.Counted"),
        ..SECOND
    };
    let store = started(&scratch, &[ALL_EVENTS, refusing]).unwrap();
    let refused = open_one(&store).unwrap();
    assert!(
        matches!(refused, Err(AppendError::Storage(_))),
        "{refused:?}"
    );
    assert_eq!(rows(&scratch, "SELECT * FROM events").unwrap(), NONE);
    assert_eq!(rows(&scratch, "SELECT * FROM user_keys").unwrap(), NONE);
    assert_eq!(tally(&scratch).unwrap(), NONE);
    let expected = [row("test.all", 1, 0), row("test.second", 1, 0)];
    assert_eq!(recorded(&scratch).unwrap(), expected);
}

#[test]
fn an_append_is_refused_once_a_row_is_missing_or_has_another_revision() {
    for change in [
        "UPDATE read_models SET revision = 2",
        "DELETE FROM read_models",
    ] {
        let scratch = Scratch::new().unwrap();
        let store = started(&scratch, &[ALL_EVENTS]).unwrap();
        scratch.raw().unwrap().execute(change, []).unwrap();
        let refused = open_one(&store).unwrap();
        assert!(matches!(refused, Err(AppendError::Storage(_))), "{change}");
        assert_eq!(rows(&scratch, "SELECT * FROM events").unwrap(), NONE);
        assert_eq!(tally(&scratch).unwrap(), NONE);
    }
}

fn behind(scratch: &Scratch, tallies: &[Tally]) -> Vec<&'static str> {
    let store = open(scratch, tallies).unwrap();
    run(store.behind_read_models()).unwrap().unwrap()
}

#[test]
fn a_missing_row_another_revision_or_an_older_sequence_is_behind() {
    let scratch = Scratch::new().unwrap();
    open_one(&started(&scratch, &[ALL_EVENTS]).unwrap())
        .unwrap()
        .unwrap();
    assert_eq!(behind(&scratch, &[ALL_EVENTS]), NONE);
    assert_eq!(behind(&scratch, &[ALL_EVENTS, SECOND]), ["test.second"]);
    let newer = Tally {
        revision: 2,
        ..ALL_EVENTS
    };
    assert_eq!(behind(&scratch, &[newer]), ["test.all"]);
    // A server without the read model appends, leaving its row behind.
    open_one(&open(&scratch, &[]).unwrap()).unwrap().unwrap();
    assert_eq!(behind(&scratch, &[ALL_EVENTS]), ["test.all"]);
}

#[test]
fn a_row_no_registered_read_model_owns_is_ignored() {
    let scratch = Scratch::new().unwrap();
    open_one(&started(&scratch, &[ALL_EVENTS, SECOND]).unwrap())
        .unwrap()
        .unwrap();
    let store = started(&scratch, &[ALL_EVENTS]).unwrap();
    open_one(&store).unwrap().unwrap();
    let expected = [row("test.all", 1, 4), row("test.second", 1, 2)];
    assert_eq!(recorded(&scratch).unwrap(), expected);
}

#[test]
fn two_read_models_cannot_share_a_name() {
    let registry = ReadModels::default().with(ALL_EVENTS).unwrap();
    let refused = registry.with(ALL_EVENTS).unwrap_err().to_string();
    assert!(refused.contains("test.all"), "{refused}");
}
