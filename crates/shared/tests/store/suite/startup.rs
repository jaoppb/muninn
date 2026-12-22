//! The master key table of `docs/event-store.md`, the file protections and the migrations.

use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

use super::support::{
    CounterEvent, Outcome, Scratch, append, counters, expecting, run, stream, user,
};
use muninn_shared::store::migrations::{Migration, MigrationError, SliceMigrations};
use muninn_shared::store::{FileWarning, MasterKeyError, OpenError, Sources, Store, StoreSettings};

fn mode(path: &Path) -> Outcome<u32> {
    Ok(run(tokio::fs::metadata(path))??.permissions().mode() & 0o777)
}

fn chmod(path: &Path, mode: u32) -> Outcome<()> {
    Ok(std::fs::set_permissions(
        path,
        Permissions::from_mode(mode),
    )?)
}

fn contents(scratch: &Scratch) -> Vec<u8> {
    run(tokio::fs::read(scratch.key())).unwrap().unwrap()
}

fn remove_key(scratch: &Scratch) {
    run(tokio::fs::remove_file(scratch.key())).unwrap().unwrap();
}

/// Why the store did not open, if it is the key's fault.
fn key_refusal(scratch: &Scratch) -> Outcome<MasterKeyError> {
    match scratch.open()? {
        Err(OpenError::MasterKey(error)) => Ok(error),
        other => Err(format!("not a key refusal: {other:?}").into()),
    }
}

fn check_rows(scratch: &Scratch) -> Outcome<i64> {
    let query = "SELECT COUNT(*) FROM master_key_check";
    Ok(scratch.raw()?.query_row(query, [], |row| row.get(0))?)
}

#[test]
fn a_new_database_creates_the_key_file_once_for_its_owner_only() {
    let scratch = Scratch::new().unwrap();
    scratch.store().unwrap();
    let key = contents(&scratch);
    assert_eq!(key.len(), 32);
    assert_eq!(mode(&scratch.key()).unwrap(), 0o600);
    assert_eq!(check_rows(&scratch).unwrap(), 1);
    scratch.store().unwrap();
    assert_eq!(contents(&scratch), key);
}

#[test]
fn a_present_key_writes_an_absent_check_row_and_then_opens() {
    let scratch = Scratch::new().unwrap();
    scratch.write_key(&[3; 32]).unwrap();
    scratch.store().unwrap();
    assert_eq!(check_rows(&scratch).unwrap(), 1);
    scratch.store().unwrap();
    assert_eq!(contents(&scratch), [3; 32]);
}

#[test]
fn a_key_that_does_not_open_the_check_value_is_refused() {
    let scratch = Scratch::new().unwrap();
    scratch.store().unwrap();
    scratch.write_key(&[3; 32]).unwrap();
    let refusal = key_refusal(&scratch).unwrap();
    assert!(matches!(refusal, MasterKeyError::Wrong(_)), "{refusal:?}");
}

#[test]
fn a_key_file_of_another_length_is_refused() {
    for length in [0, 31, 33] {
        let scratch = Scratch::new().unwrap();
        scratch.write_key(&vec![3; length]).unwrap();
        let refusal = key_refusal(&scratch).unwrap();
        assert!(matches!(refusal, MasterKeyError::Length(_)), "{refusal:?}");
    }
}

#[test]
fn a_missing_key_is_not_replaced_once_there_is_a_check_value() {
    let scratch = Scratch::new().unwrap();
    scratch.store().unwrap();
    remove_key(&scratch);
    let refusal = key_refusal(&scratch).unwrap();
    assert!(matches!(refusal, MasterKeyError::Missing(_)), "{refusal:?}");
    assert!(!scratch.key().exists());
}

#[test]
fn a_missing_key_is_not_created_for_a_database_with_events() {
    let scratch = Scratch::new().unwrap();
    let store = scratch.store().unwrap();
    let mine = stream(user());
    let events = [CounterEvent::Opened];
    append(
        &counters(&store),
        expecting(mine, muninn_core::event_store::ExpectedVersion::NoStream),
        &events,
    )
    .unwrap()
    .unwrap();
    drop(store);
    remove_key(&scratch);
    let raw = scratch.raw().unwrap();
    raw.execute("DELETE FROM master_key_check", []).unwrap();
    let refusal = key_refusal(&scratch).unwrap();
    assert!(matches!(refusal, MasterKeyError::Missing(_)), "{refusal:?}");
    assert!(!scratch.key().exists());
}

#[test]
fn the_database_its_log_and_its_directory_are_private() {
    let scratch = Scratch::new().unwrap();
    let opened = scratch.open().unwrap().unwrap();
    assert_eq!(mode(&scratch.path("data")).unwrap(), 0o700);
    for file in ["muninn.db", "muninn.db-wal", "muninn.db-shm"] {
        let file = scratch.path("data").join(file);
        assert_eq!(mode(&file).unwrap(), 0o600, "{}", file.display());
    }
    assert_eq!(opened.warnings(), []);
}

#[test]
fn files_readable_by_others_are_warned_about_and_left_as_they_are() {
    let scratch = Scratch::new().unwrap();
    scratch.store().unwrap();
    chmod(&scratch.database(), 0o640).unwrap();
    chmod(&scratch.key(), 0o604).unwrap();
    chmod(&scratch.path("data"), 0o755).unwrap();
    let opened = scratch.open().unwrap().unwrap();
    let directory = run(tokio::fs::canonicalize(scratch.path("data")))
        .unwrap()
        .unwrap();
    let expected = [
        FileWarning::DatabaseReadable(scratch.database()),
        FileWarning::DirectoryOpen(directory),
        FileWarning::KeyReadable(scratch.key()),
    ];
    assert_eq!(opened.warnings(), expected);
    assert_eq!(mode(&scratch.path("data")).unwrap(), 0o755);
    assert_eq!(mode(&scratch.database()).unwrap(), 0o640);
}

#[test]
fn a_key_beside_the_database_is_warned_about() {
    let scratch = Scratch::new().unwrap();
    let key = scratch.path("data/master.key");
    let settings = StoreSettings::new(scratch.database(), &key);
    let opened = run(Store::open(settings, Sources::default()))
        .unwrap()
        .unwrap();
    assert_eq!(opened.warnings(), [FileWarning::KeyBesideDatabase(key)]);
    let warning = opened.warnings()[0].to_string();
    assert!(warning.contains("beside the database"), "{warning}");
}

const NOTES: &[Migration] = &[Migration::new(1, "CREATE TABLE notes (body TEXT) STRICT;")];
const EDITED: &[Migration] = &[Migration::new(1, "CREATE TABLE notes (body BLOB) STRICT;")];
const BROKEN: &[Migration] = &[
    Migration::new(1, "CREATE TABLE notes (body TEXT) STRICT;"),
    Migration::new(2, "CREATE TABLE;"),
];
const UNORDERED: &[Migration] = &[Migration::new(2, "SELECT 1;")];

fn open_with(scratch: &Scratch, steps: &'static [Migration]) -> Outcome<Result<(), OpenError>> {
    let settings = StoreSettings::new(scratch.database(), scratch.key())
        .with_migrations(SliceMigrations::new("notes", steps));
    Ok(run(Store::open(settings, Sources::default()))?.map(drop))
}

fn migration_refusal(scratch: &Scratch, steps: &'static [Migration]) -> Outcome<MigrationError> {
    match open_with(scratch, steps)? {
        Err(OpenError::Migration(error)) => Ok(error),
        other => Err(format!("not a migration refusal: {other:?}").into()),
    }
}

#[test]
fn an_edited_migration_is_refused() {
    let scratch = Scratch::new().unwrap();
    open_with(&scratch, NOTES).unwrap().unwrap();
    open_with(&scratch, NOTES).unwrap().unwrap();
    let refusal = migration_refusal(&scratch, EDITED).unwrap();
    assert!(
        matches!(&refusal, MigrationError::Edited { slice, version: 1 } if slice == "notes"),
        "{refusal:?}"
    );
}

#[test]
fn a_database_newer_than_the_binary_is_refused() {
    let scratch = Scratch::new().unwrap();
    open_with(&scratch, NOTES).unwrap().unwrap();
    let refusal = migration_refusal(&scratch, &[]).unwrap();
    assert!(
        matches!(&refusal, MigrationError::Unknown { slice, version: 1 } if slice == "notes"),
        "{refusal:?}"
    );
}

#[test]
fn pending_migrations_apply_all_or_nothing() {
    let scratch = Scratch::new().unwrap();
    migration_refusal(&scratch, BROKEN).unwrap();
    let query = "SELECT COUNT(*) FROM sqlite_schema WHERE type = 'table'";
    let tables: i64 = scratch
        .raw()
        .unwrap()
        .query_row(query, [], |row| row.get(0))
        .unwrap();
    assert_eq!(tables, 0);
    open_with(&scratch, NOTES).unwrap().unwrap();
}

#[test]
fn migrations_must_be_numbered_in_order() {
    let scratch = Scratch::new().unwrap();
    let refusal = migration_refusal(&scratch, UNORDERED).unwrap();
    assert!(matches!(refusal, MigrationError::Misnumbered("notes")));
}
