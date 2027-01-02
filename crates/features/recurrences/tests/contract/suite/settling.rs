//! Confirming an occurrence as an entry, and what voiding that entry does.

use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::money::{Currency, Money};
use muninn_core::occurrence::State;
use muninn_recurrences::application::{
    OccurrenceView, RecurrenceRefusal, RecurrenceView, Recurrences, VoidedEntry,
};
use muninn_recurrences::domain::{Adjustment, Amount, EntryId, Overdue, RecurrenceError};
use muninn_shared::ids::UuidV7Ids;

use super::support::{
    Outcome, World, change, date, entry, first_seen, memory, refused_as, run, seeing, sqlite,
    stale, user,
};

fn voiding(owner: UserId, entry: EntryId) -> VoidedEntry {
    VoidedEntry::new(owner, entry, UuidV7Ids.generate())
}

async fn a_confirmation_registers_the_entry_the_occurrence_describes<R: Recurrences>(
    world: World<R>,
) -> Outcome<()> {
    let declared = world.declare(user()).await?;
    let value = Amount::new(Money::new(700, Currency::BRL)).unwrap();
    let moved = Adjustment::new(Some(value), Some(date("2027-02-15"))).unwrap();
    let asked = first_seen(&declared, "2027-02");
    let adjusted = world.book.adjust(asked, moved).await?;
    let paid = entry();
    let confirmed = world.book.confirm(seeing(&adjusted), paid).await?;
    assert_eq!(*confirmed.kept().standing().state(), State::Confirmed(paid));
    drafted_as_adjusted(&world, &adjusted, paid);
    is_read_as_confirmed(&world, &confirmed).await
}

fn drafted_as_adjusted<R: Recurrences>(world: &World<R>, adjusted: &OccurrenceView, paid: EntryId) {
    let drafts = world.entries.drafts();
    assert_eq!(drafts.len(), 1);
    let found = (drafts[0].entry(), drafts[0].date());
    assert_eq!(found, (paid, date("2027-02-15")));
    assert_eq!(drafts[0].terms(), adjusted.terms());
    assert_eq!(drafts[0].terms().value().money().minor_units(), 700);
}

async fn is_read_as_confirmed<R: Recurrences>(
    world: &World<R>,
    confirmed: &OccurrenceView,
) -> Outcome<()> {
    let place = confirmed.place();
    let period = confirmed.kept().period();
    let read = world.book.occurrence(place.key(), period).await?;
    assert_eq!(read.place().version(), place.version());
    assert_eq!(read.kept(), confirmed.kept());
    assert_eq!(read.kept().date(), date("2027-02-15"));
    Ok(())
}

async fn the_same_confirmation_again_changes_nothing<R: Recurrences>(
    world: World<R>,
) -> Outcome<()> {
    let declared = world.declare(user()).await?;
    let asked = first_seen(&declared, "2027-02");
    let paid = entry();
    let confirmed = world.book.confirm(asked, paid).await?;
    let again = world.book.confirm(asked, paid).await?;
    assert_eq!(again.place().version(), confirmed.place().version());
    refuses_to_settle_it_again(&world, &confirmed).await;
    assert_eq!(world.entries.drafts().len(), 1);
    Ok(())
}

async fn refuses_to_settle_it_again<R: Recurrences>(world: &World<R>, confirmed: &OccurrenceView) {
    let other = world.book.confirm(seeing(confirmed), entry()).await;
    assert!(refused_as(&other, RecurrenceError::OccurrenceConfirmed));
    let skipped = world.book.skip(seeing(confirmed)).await;
    assert!(refused_as(&skipped, RecurrenceError::OccurrenceConfirmed));
}

async fn a_refused_or_late_confirmation_changes_nothing<R: Recurrences>(
    world: World<R>,
) -> Outcome<()> {
    let declared = world.declare(user()).await?;
    let skipped = world.book.skip(first_seen(&declared, "2027-03")).await?;
    let late = first_seen(&declared, "2027-02");
    assert!(stale(&world.book.confirm(late, entry()).await));
    world.entries.refuse();
    is_refused_by_the_entries(&world, &skipped).await?;
    assert_eq!(world.entries.drafts().len(), 0);
    Ok(())
}

/// February stays pending, at the version the skip of March left.
async fn is_refused_by_the_entries<R: Recurrences>(
    world: &World<R>,
    skipped: &OccurrenceView,
) -> Outcome<()> {
    let key = skipped.place().key();
    let february = "2027-02".parse()?;
    let fresh = world.book.occurrence(key, february).await?;
    let refused = world.book.confirm(seeing(&fresh), entry()).await;
    assert!(matches!(refused, Err(RecurrenceRefusal::Entry(_))));
    let read = world.book.occurrence(key, february).await?;
    assert!(read.kept().standing().is_pending());
    assert_eq!(read.place().version(), skipped.place().version());
    Ok(())
}

async fn a_voided_entry_returns_the_occurrence_to_pending<R: Recurrences>(
    world: World<R>,
) -> Outcome<()> {
    let declared = world.declare(user()).await?;
    let paid = entry();
    let asked = first_seen(&declared, "2027-02");
    let confirmed = world.book.confirm(asked, paid).await?;
    let pending = voided(&world, &confirmed, paid).await?;
    voids_nothing_more(&world, &pending, paid).await?;
    takes_only_a_new_id(&world, &pending, paid).await
}

/// Voids the entry of `confirmed` and reads the occurrence again.
async fn voided<R: Recurrences>(
    world: &World<R>,
    confirmed: &OccurrenceView,
    paid: EntryId,
) -> Outcome<OccurrenceView> {
    let key = confirmed.place().key();
    let asked = voiding(key.owner(), paid);
    let part = world.book.entry_voided(asked).await?.ok_or("no part")?;
    world.entries.void(part).await?;
    let period = confirmed.kept().period();
    let pending = world.book.occurrence(key, period).await?;
    let standing = pending.kept().standing();
    assert_eq!([standing.is_pending(), standing.had_entry()], [true, true]);
    Ok(pending)
}

async fn voids_nothing_more<R: Recurrences>(
    world: &World<R>,
    pending: &OccurrenceView,
    paid: EntryId,
) -> Outcome<()> {
    let owner = pending.place().key().owner();
    let again = world.book.entry_voided(voiding(owner, paid)).await?;
    assert!(again.is_none());
    let unknown = world.book.entry_voided(voiding(owner, entry())).await?;
    assert!(unknown.is_none());
    Ok(())
}

async fn takes_only_a_new_id<R: Recurrences>(
    world: &World<R>,
    pending: &OccurrenceView,
    paid: EntryId,
) -> Outcome<()> {
    let taken = world.book.confirm(seeing(pending), paid).await;
    assert!(matches!(taken, Err(RecurrenceRefusal::EntryTaken)));
    let fresh = entry();
    let again = world.book.confirm(seeing(pending), fresh).await?;
    assert_eq!(*again.kept().standing().state(), State::Confirmed(fresh));
    Ok(())
}

async fn occurrences_kept_by_an_ended_recurrence_are_still_confirmed<R: Recurrences>(
    world: World<R>,
) -> Outcome<()> {
    let declared = world.declare(user()).await?;
    world.today_is("2027-03-01");
    let kept = Some(Overdue::Keep);
    let ended = world.book.end(change(&declared), kept).await?;
    let paid = entry();
    let asked = first_seen(&ended, "2027-01");
    let confirmed = world.book.confirm(asked, paid).await?;
    assert_eq!(*confirmed.kept().standing().state(), State::Confirmed(paid));
    leaves_the_other_to_settle(&world, &ended).await
}

async fn leaves_the_other_to_settle<R: Recurrences>(
    world: &World<R>,
    ended: &RecurrenceView,
) -> Outcome<()> {
    let skipped = world.book.skip(first_seen(ended, "2027-02")).await;
    assert!(stale(&skipped));
    let owner = ended.profile().key().owner();
    assert_eq!(world.book.upcoming(owner, 30).await?.len(), 1);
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
    a_confirmation_registers_the_entry_the_occurrence_describes
        => confirmed_in_memory, confirmed_on_sqlite;
    the_same_confirmation_again_changes_nothing => repeated_in_memory, repeated_on_sqlite;
    a_refused_or_late_confirmation_changes_nothing => refused_in_memory, refused_on_sqlite;
    a_voided_entry_returns_the_occurrence_to_pending => voided_in_memory, voided_on_sqlite;
    occurrences_kept_by_an_ended_recurrence_are_still_confirmed
        => kept_in_memory, kept_on_sqlite;
}
