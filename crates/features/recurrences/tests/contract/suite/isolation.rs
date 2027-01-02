//! One person cannot read or change another's recurrences.

use muninn_core::event_store::StreamVersion;
use muninn_core::ids::IdGenerator as _;
use muninn_recurrences::application::{
    DateRange, OccurrenceChange, PageQuery, RecurrenceChange, RecurrenceRefusal, Recurrences,
    VoidedEntry, WriteError,
};
use muninn_recurrences::domain::{Adjustment, EditRequest, EntryId, RecurrenceKey};
use muninn_shared::ids::UuidV7Ids;

use super::support::{
    Outcome, World, date, declaration, entry, first_seen, memory, plan, request, run, seen, sqlite,
    terms, user,
};

fn unknown<T>(result: &Result<T, RecurrenceRefusal>) -> bool {
    matches!(result, Err(RecurrenceRefusal::Unknown))
}

async fn a_stranger_reads_nothing<R: Recurrences>(world: World<R>) -> Outcome<()> {
    let declared = world.declare(user()).await?;
    let stranger = user();
    let theirs = RecurrenceKey::new(stranger, declared.profile().key().recurrence_id());
    assert!(unknown(&world.book.get(theirs).await));
    let range = DateRange::new(date("2027-01-01"), date("2027-12-31")).ok_or("range")?;
    assert!(unknown(&world.book.dates(theirs, range).await));
    let listed = world.book.list(stranger, PageQuery::default()).await?;
    assert_eq!(listed.items(), []);
    Ok(())
}

async fn a_stranger_changes_nothing<R: Recurrences>(world: World<R>) -> Outcome<()> {
    let declared = world.declare(user()).await?;
    let theirs = RecurrenceKey::new(user(), declared.profile().key().recurrence_id());
    let change = seen(theirs, declared.profile().version());
    refused_every_change(&world, change).await;
    refused_its_id(&world, theirs).await;
    let kept = world.book.get(declared.profile().key()).await?;
    assert_eq!(kept, declared);
    Ok(())
}

async fn refused_every_change<R: Recurrences>(world: &World<R>, change: RecurrenceChange) {
    let edit = EditRequest::new(plan(terms()), date("2027-03-01"));
    assert!(unknown(&world.book.edit(change, edit).await));
    assert!(unknown(&world.book.end(change, None).await));
    refused_to_stop(world, change).await;
}

async fn refused_to_stop<R: Recurrences>(world: &World<R>, change: RecurrenceChange) {
    assert!(unknown(&world.book.pause(change, None).await));
    assert!(unknown(&world.book.resume(change).await));
}

async fn refused_its_id<R: Recurrences>(world: &World<R>, theirs: RecurrenceKey) {
    let again = declaration(terms());
    let taken = world.book.declare(request(theirs), again).await;
    let expected = matches!(taken, Err(RecurrenceRefusal::Write(WriteError::IdTaken)));
    assert!(expected);
}

/// Somebody else asking about a recurrence, at the version its owner sees.
#[derive(Clone, Copy)]
struct Stranger {
    key: RecurrenceKey,
    version: StreamVersion,
}

impl Stranger {
    fn asks(self, period: &str) -> OccurrenceChange {
        OccurrenceChange::new(seen(self.key, self.version), period.parse().unwrap())
    }
}

async fn a_stranger_settles_no_occurrence<R: Recurrences>(world: World<R>) -> Outcome<()> {
    let declared = world.declare(user()).await?;
    let paid = entry();
    let confirmed = world.book.confirm(first_seen(&declared, "2027-01"), paid);
    let version = confirmed.await?.place().version();
    let key = RecurrenceKey::new(user(), declared.profile().key().recurrence_id());
    let stranger = Stranger { key, version };
    refused_every_settling(&world, stranger).await;
    read_no_occurrence(&world, stranger).await?;
    voided_nothing(&world, stranger, paid).await?;
    let kept = world.book.get(declared.profile().key()).await?;
    assert_eq!(kept.profile().version(), version);
    Ok(())
}

async fn refused_every_settling<R: Recurrences>(world: &World<R>, stranger: Stranger) {
    let asked = stranger.asks("2027-02");
    let moved = Adjustment::new(None, Some(date("2027-02-15"))).unwrap();
    assert!(unknown(&world.book.confirm(asked, entry()).await));
    assert!(unknown(&world.book.adjust(asked, moved).await));
    refused_every_skip(world, stranger).await;
}

async fn refused_every_skip<R: Recurrences>(world: &World<R>, stranger: Stranger) {
    let asked = stranger.asks("2027-02");
    assert!(unknown(&world.book.unadjust(asked).await));
    assert!(unknown(&world.book.skip(asked).await));
    assert!(unknown(&world.book.undo_skip(asked).await));
}

async fn read_no_occurrence<R: Recurrences>(world: &World<R>, stranger: Stranger) -> Outcome<()> {
    let period = "2027-02".parse()?;
    assert!(unknown(&world.book.occurrence(stranger.key, period).await));
    let range = DateRange::new(date("2027-01-01"), date("2027-12-31")).ok_or("range")?;
    assert!(unknown(&world.book.occurrences(stranger.key, range).await));
    world.today_is("2027-03-01");
    let upcoming = world.book.upcoming(stranger.key.owner(), 366).await?;
    assert_eq!(upcoming.len(), 0);
    Ok(())
}

async fn voided_nothing<R: Recurrences>(
    world: &World<R>,
    stranger: Stranger,
    paid: EntryId,
) -> Outcome<()> {
    let all = seen(stranger.key, stranger.version);
    assert!(unknown(&world.book.skip_overdue(all).await));
    let voided = VoidedEntry::new(stranger.key.owner(), paid, UuidV7Ids.generate());
    assert!(world.book.entry_voided(voided).await?.is_none());
    assert_eq!(world.entries.drafts().len(), 1);
    Ok(())
}

#[test]
fn a_stranger_settles_no_occurrence_in_memory() {
    run(a_stranger_settles_no_occurrence(memory())).unwrap();
}

#[test]
fn a_stranger_settles_no_occurrence_on_sqlite() {
    run(a_stranger_settles_no_occurrence(sqlite().unwrap())).unwrap();
}

#[test]
fn a_stranger_reads_nothing_in_memory() {
    run(a_stranger_reads_nothing(memory())).unwrap();
}

#[test]
fn a_stranger_reads_nothing_on_sqlite() {
    run(a_stranger_reads_nothing(sqlite().unwrap())).unwrap();
}

#[test]
fn a_stranger_changes_nothing_in_memory() {
    run(a_stranger_changes_nothing(memory())).unwrap();
}

#[test]
fn a_stranger_changes_nothing_on_sqlite() {
    run(a_stranger_changes_nothing(sqlite().unwrap())).unwrap();
}
