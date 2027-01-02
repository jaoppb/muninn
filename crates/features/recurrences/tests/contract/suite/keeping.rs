//! What is declared is kept, changed at the version seen and listed newest first.

use muninn_recurrences::application::{
    DateRange, PageQuery, PageSize, RecurrenceRefusal, RecurrenceView, Recurrences, WriteError,
};
use muninn_recurrences::domain::{EditRequest, RecurrenceError, RecurrenceStatus};

use super::support::{
    Outcome, World, change, date, declaration, memory, plan, request, run, sqlite, terms, user,
};

async fn a_declared_recurrence_is_read_back<R: Recurrences>(world: World<R>) -> Outcome<()> {
    let owner = user();
    let declared = world.declare(owner).await?;
    let found = world.book.get(declared.profile().key()).await?;
    assert_eq!(found, declared);
    assert_eq!(found.next_date(), Some(date("2027-01-10")));
    let again = request(declared.profile().key());
    let taken = world.book.declare(again, declaration(terms())).await;
    let taken = matches!(taken, Err(RecurrenceRefusal::Write(WriteError::IdTaken)));
    assert!(taken);
    Ok(())
}

async fn every_change_is_kept<R: Recurrences>(world: World<R>) -> Outcome<()> {
    let declared = world.declare(user()).await?;
    let paused = world.book.pause(change(&declared), None).await?;
    assert_eq!(paused.next_date(), None);
    world.today_is("2027-02-01");
    let resumed = world.book.resume(change(&paused)).await?;
    assert_eq!(resumed.next_date(), Some(date("2027-02-10")));
    let request = EditRequest::new(plan(terms()), date("2027-03-01"));
    let edited = world.book.edit(change(&resumed), request).await?;
    ends_for_good(&world, &edited).await
}

async fn ends_for_good<R: Recurrences>(world: &World<R>, edited: &RecurrenceView) -> Outcome<()> {
    let ended = world.book.end(change(edited), None).await?;
    let found = world.book.get(ended.profile().key()).await?;
    assert_eq!(found, ended);
    assert_eq!(
        found.profile().recurrence().status(),
        RecurrenceStatus::Ended
    );
    refused_once_ended(world, &found).await
}

async fn refused_once_ended<R: Recurrences>(
    world: &World<R>,
    ended: &RecurrenceView,
) -> Outcome<()> {
    let refused = world.book.pause(change(ended), None).await;
    let expected = matches!(
        refused,
        Err(RecurrenceRefusal::State(RecurrenceError::Ended))
    );
    assert!(expected);
    Ok(())
}

async fn a_change_of_an_old_version_is_stale<R: Recurrences>(world: World<R>) -> Outcome<()> {
    let declared = world.declare(user()).await?;
    world.book.pause(change(&declared), None).await?;
    let late = world.book.end(change(&declared), None).await;
    let stale = matches!(late, Err(RecurrenceRefusal::Write(WriteError::Stale)));
    assert!(stale);
    Ok(())
}

async fn the_list_is_paged_newest_first<R: Recurrences>(world: World<R>) -> Outcome<()> {
    let owner = user();
    let mut declared = Vec::new();
    for _ in 0..3 {
        declared.push(world.declare(owner).await?);
    }
    declared.reverse();
    let two = PageQuery::new(PageSize::new(2).ok_or("size")?);
    let first = world.book.list(owner, two).await?;
    assert_eq!(first.items(), declared.get(..2).ok_or("two")?);
    let rest = world.book.list(owner, two.after(first.next())).await?;
    assert_eq!(rest.items(), declared.get(2..).ok_or("one")?);
    assert_eq!(rest.next(), None);
    Ok(())
}

async fn dates_are_those_of_the_range<R: Recurrences>(world: World<R>) -> Outcome<()> {
    let declared = world.declare(user()).await?;
    let range = DateRange::new(date("2027-02-01"), date("2027-03-31")).ok_or("range")?;
    let found = world.book.dates(declared.profile().key(), range).await?;
    let found: Vec<_> = found.iter().map(|each| each.date().to_string()).collect();
    assert_eq!(found, ["2027-02-10", "2027-03-10"]);
    Ok(())
}

macro_rules! on_both {
    ($($behaviour:ident => $memory:ident, $sqlite:ident;)*) => {$(
        #[test]
        fn $memory() {
            run($behaviour(memory())).unwrap();
        }

        #[test]
        fn $sqlite() {
            run($behaviour(sqlite().unwrap())).unwrap();
        }
    )*};
}

on_both! {
    a_declared_recurrence_is_read_back => read_back_in_memory, read_back_on_sqlite;
    every_change_is_kept => changes_in_memory, changes_on_sqlite;
    a_change_of_an_old_version_is_stale => stale_in_memory, stale_on_sqlite;
    the_list_is_paged_newest_first => paged_in_memory, paged_on_sqlite;
    dates_are_those_of_the_range => dates_in_memory, dates_on_sqlite;
}
