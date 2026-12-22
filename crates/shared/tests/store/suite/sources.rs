//! Subkeys, clocks and ids: the production ones and their deterministic fakes.

use super::support::{
    CounterEvent, Outcome, Scratch, append, counters, expecting, run, stream, user,
};
use std::num::NonZeroU32;

use muninn_core::calendar::{Clock as _, Instant};
use muninn_core::event_store::ExpectedVersion;
use muninn_core::ids::IdGenerator as _;
use muninn_shared::clock::{ManualClock, SystemClock};
use muninn_shared::ids::{SequentialIds, UuidV7Ids};
use muninn_shared::store::{PASSWORD_PEPPER, Sources, Store, StoreSettings};

fn derived(store: &Store, label: &str) -> Outcome<[u8; 32]> {
    Ok(*store.subkey(label).ok_or("no subkey")?.bytes())
}

fn with_key(key: u8) -> Outcome<Store> {
    let scratch = Scratch::new()?;
    scratch.write_key(&[key; 32])?;
    scratch.store()
}

#[test]
fn a_subkey_is_stable_and_differs_per_label_and_master_key() {
    let store = with_key(7).unwrap();
    let pepper = derived(&store, PASSWORD_PEPPER).unwrap();
    assert_eq!(derived(&store, PASSWORD_PEPPER).unwrap(), pepper);
    // HKDF-SHA-256 of 32 bytes of 7, no salt, the label as info; computed independently.
    let expected = [
        0xa9, 0x4d, 0x1f, 0x3d, 0xd8, 0x16, 0x07, 0xf6, 0xda, 0x65, 0xfb, 0x21, 0xb3, 0x0d, 0x65,
        0x5e, 0x5c, 0xd2, 0x65, 0x2a, 0xde, 0xac, 0xd4, 0xc0, 0x1e, 0xaf, 0xa0, 0xed, 0x19, 0x70,
        0x4c, 0xc8,
    ];
    assert_eq!(pepper, expected);
    assert_ne!(derived(&store, "another-label").unwrap(), pepper);
    let other = with_key(8).unwrap();
    assert_ne!(derived(&other, PASSWORD_PEPPER).unwrap(), pepper);
    assert_ne!(pepper, [7; 32]);
}

#[test]
fn a_subkey_never_prints_its_bytes() {
    let subkey = with_key(7).unwrap().subkey(PASSWORD_PEPPER).unwrap();
    assert_eq!(format!("{subkey:?}"), "Subkey(redacted)");
}

#[test]
fn production_ids_are_version_seven_and_distinct() {
    let (first, second) = (UuidV7Ids.next_uuid(), UuidV7Ids.next_uuid());
    assert_eq!(first.get_version_num(), 7);
    assert_ne!(first, second);
}

#[test]
fn fake_ids_repeat_from_run_to_run() {
    let (ids, again) = (SequentialIds::default(), SequentialIds::default());
    let first = ids.next_uuid();
    assert_eq!(first, again.next_uuid());
    assert_eq!(first.get_version_num(), 7);
    assert!(ids.next_uuid() > first);
}

#[test]
fn the_system_clock_is_past_2025_and_the_fake_moves_only_when_told() {
    assert!(SystemClock.now() > Instant::from_unix_millis(1_735_689_600_000));
    let clock = ManualClock::new(Instant::from_unix_millis(1));
    assert_eq!(clock.now(), Instant::from_unix_millis(1));
    clock.set(Instant::from_unix_millis(2));
    assert_eq!(clock.now(), Instant::from_unix_millis(2));
}

/// A store whose clock stands at 42 ms and whose ids count from 1.
fn deterministic(scratch: &Scratch) -> Store {
    let settings = StoreSettings::new(scratch.database(), scratch.key());
    let clock = ManualClock::new(Instant::from_unix_millis(42));
    let sources = Sources::new(clock, SequentialIds::default());
    let opened = run(Store::open(settings, sources)).unwrap().unwrap();
    opened.store().clone()
}

#[test]
fn the_store_records_events_with_its_clock_and_ids() {
    let scratch = Scratch::new().unwrap();
    let store = deterministic(&scratch);
    let mine = expecting(stream(user()), ExpectedVersion::NoStream);
    let appended = append(&counters(&store), mine, &[CounterEvent::Opened]);
    appended.unwrap().unwrap();
    let read = run(store.log().read_from(0, NonZeroU32::MIN));
    let events = read.unwrap().unwrap();
    let header = events[0].envelope().header();
    assert_eq!(header.recorded_at(), Instant::from_unix_millis(42));
    let first = SequentialIds::default().next_uuid();
    assert_eq!(header.event_id().to_string(), first.to_string());
}
