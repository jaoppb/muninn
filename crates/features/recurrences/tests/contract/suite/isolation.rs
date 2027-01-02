//! One person cannot read or change another's recurrences.

use muninn_recurrences::application::{
    DateRange, PageQuery, RecurrenceChange, RecurrenceRefusal, Recurrences, WriteError,
};
use muninn_recurrences::domain::{EditRequest, RecurrenceKey};

use super::support::{
    Outcome, World, date, declaration, memory, plan, request, run, seen, sqlite, terms, user,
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
    assert!(unknown(&world.book.end(change).await));
    refused_to_stop(world, change).await;
}

async fn refused_to_stop<R: Recurrences>(world: &World<R>, change: RecurrenceChange) {
    assert!(unknown(&world.book.pause(change).await));
    assert!(unknown(&world.book.resume(change).await));
}

async fn refused_its_id<R: Recurrences>(world: &World<R>, theirs: RecurrenceKey) {
    let again = declaration(terms());
    let taken = world.book.declare(request(theirs), again).await;
    let expected = matches!(taken, Err(RecurrenceRefusal::Write(WriteError::IdTaken)));
    assert!(expected);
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
