//! Adjusting and skipping occurrences, and the list of those to settle.

use muninn_core::ids::UserId;
use muninn_core::money::{Currency, Money};
use muninn_core::occurrence::State;
use muninn_recurrences::application::{
    DateRange, OccurrenceChange, OccurrenceView, RecurrenceView, Recurrences,
};
use muninn_recurrences::domain::{Adjustment, Amount, Overdue, RecurrenceError, RecurrenceStatus};

use super::support::{
    Outcome, World, change, date, first_seen, memory, refused_as, run, seeing, sqlite, stale, user,
};

fn moved(day: &str) -> Adjustment {
    let value = Amount::new(Money::new(700, Currency::BRL)).unwrap();
    Adjustment::new(Some(value), Some(date(day))).unwrap()
}

fn days(found: &[OccurrenceView]) -> Vec<String> {
    let dates = found.iter().map(|each| each.kept().date().to_string());
    dates.collect()
}

fn states(found: &[OccurrenceView]) -> Vec<&'static str> {
    let named = found
        .iter()
        .map(|each| match each.kept().standing().state() {
            State::Pending => "pending",
            State::Confirmed(_) => "confirmed",
            State::Skipped => "skipped",
        });
    named.collect()
}

async fn an_adjustment_is_kept_and_can_be_removed<R: Recurrences>(world: World<R>) -> Outcome<()> {
    let declared = world.declare(user()).await?;
    let asked = first_seen(&declared, "2027-02");
    let adjusted = world.book.adjust(asked, moved("2027-02-15")).await?;
    let dates = [adjusted.kept().date(), adjusted.kept().scheduled()];
    assert_eq!(dates, [date("2027-02-15"), date("2027-02-10")]);
    assert_eq!(adjusted.terms().value().money().minor_units(), 700);
    is_read_as_written(&world, &adjusted, asked).await?;
    is_removed_once(&world, &adjusted).await
}

async fn is_read_as_written<R: Recurrences>(
    world: &World<R>,
    adjusted: &OccurrenceView,
    before: OccurrenceChange,
) -> Outcome<()> {
    let late = world.book.adjust(before, moved("2027-02-16")).await;
    assert!(stale(&late));
    let place = adjusted.place();
    let read = world.book.occurrence(place.key(), adjusted.kept().period());
    let found = read.await?.kept().adjustment();
    assert_eq!(found, adjusted.kept().adjustment());
    Ok(())
}

async fn is_removed_once<R: Recurrences>(
    world: &World<R>,
    adjusted: &OccurrenceView,
) -> Outcome<()> {
    let removed = world.book.unadjust(seeing(adjusted)).await?;
    let found = (removed.kept().date(), removed.kept().adjustment());
    assert_eq!(found, (date("2027-02-10"), None));
    let again = world.book.unadjust(seeing(&removed)).await?;
    assert_eq!(again.place().version(), removed.place().version());
    Ok(())
}

async fn a_skip_is_kept_and_can_be_undone<R: Recurrences>(world: World<R>) -> Outcome<()> {
    let declared = world.declare(user()).await?;
    let skipped = world.book.skip(first_seen(&declared, "2027-02")).await?;
    refuses_a_skipped_one(&world, &skipped).await;
    let undone = world.book.undo_skip(seeing(&skipped)).await?;
    refuses_what_is_not_there(&world, &undone).await
}

async fn refuses_a_skipped_one<R: Recurrences>(world: &World<R>, skipped: &OccurrenceView) {
    assert_eq!(states(std::slice::from_ref(skipped)), ["skipped"]);
    let again = world.book.skip(seeing(skipped)).await;
    assert!(refused_as(&again, RecurrenceError::OccurrenceSkipped));
    let asked = seeing(skipped);
    let adjusted = world.book.adjust(asked, moved("2027-02-15")).await;
    assert!(refused_as(&adjusted, RecurrenceError::OccurrenceSkipped));
}

async fn refuses_what_is_not_there<R: Recurrences>(
    world: &World<R>,
    undone: &OccurrenceView,
) -> Outcome<()> {
    assert_eq!(states(std::slice::from_ref(undone)), ["pending"]);
    let again = world.book.undo_skip(seeing(undone)).await;
    assert!(refused_as(&again, RecurrenceError::OccurrenceNotSkipped));
    let fresh = world.book.get(undone.place().key()).await?;
    let none = world.book.skip(first_seen(&fresh, "2026-12")).await;
    assert!(refused_as(&none, RecurrenceError::NoOccurrence));
    Ok(())
}

async fn every_overdue_occurrence_is_skipped_in_one_request<R: Recurrences>(
    world: World<R>,
) -> Outcome<()> {
    let declared = world.declare(user()).await?;
    world.today_is("2027-03-01");
    let skipped = world.book.skip_overdue(change(&declared)).await?;
    let range = DateRange::new(date("2027-01-01"), date("2027-03-31")).ok_or("range")?;
    let key = skipped.profile().key();
    let found = world.book.occurrences(key, range).await?;
    assert_eq!(states(&found), ["skipped", "skipped", "pending"]);
    assert_eq!(days(&found), ["2027-01-10", "2027-02-10", "2027-03-10"]);
    let again = world.book.skip_overdue(change(&skipped)).await?;
    assert_eq!(again.profile().version(), skipped.profile().version());
    Ok(())
}

async fn the_list_has_every_overdue_occurrence_and_the_days_asked_oldest_first<R: Recurrences>(
    world: World<R>,
) -> Outcome<()> {
    let owner = user();
    let rent = world.declare(owner).await?;
    let gym = world.declare(owner).await?;
    world.declare(user()).await?;
    world.today_is("2027-03-01");
    settle_some(&world, &rent, &gym).await?;
    lists_them_oldest_first(&world, owner).await?;
    reaches_the_days_asked(&world, owner).await
}

/// Skips February of `rent` and moves January of `gym` after it.
async fn settle_some<R: Recurrences>(
    world: &World<R>,
    rent: &RecurrenceView,
    gym: &RecurrenceView,
) -> Outcome<()> {
    world.book.skip(first_seen(rent, "2027-02")).await?;
    let asked = first_seen(gym, "2027-01");
    world.book.adjust(asked, moved("2027-02-20")).await?;
    Ok(())
}

async fn lists_them_oldest_first<R: Recurrences>(world: &World<R>, owner: UserId) -> Outcome<()> {
    let found = world.book.upcoming(owner, 30).await?;
    let expected = [
        "2027-01-10",
        "2027-02-10",
        "2027-02-20",
        "2027-03-10",
        "2027-03-10",
    ];
    assert_eq!(days(&found), expected);
    let overdue: Vec<_> = found.iter().map(OccurrenceView::is_overdue).collect();
    assert_eq!(overdue, [true, true, true, false, false]);
    Ok(())
}

async fn reaches_the_days_asked<R: Recurrences>(world: &World<R>, owner: UserId) -> Outcome<()> {
    assert_eq!(world.book.upcoming(owner, 8).await?.len(), 3);
    world.today_is("2027-03-02");
    assert_eq!(world.book.upcoming(owner, 8).await?.len(), 5);
    Ok(())
}

async fn a_stop_asks_what_happens_to_the_overdue_occurrences<R: Recurrences>(
    world: World<R>,
) -> Outcome<()> {
    let declared = world.declare(user()).await?;
    world.today_is("2027-03-01");
    refuses_a_silent_stop(&world, &declared).await;
    let paused = keeps_them_when_asked(&world, &declared).await?;
    skips_them_when_asked(&world, &paused).await
}

async fn refuses_a_silent_stop<R: Recurrences>(world: &World<R>, declared: &RecurrenceView) {
    let silent = world.book.pause(change(declared), None).await;
    assert!(refused_as(&silent, RecurrenceError::OverdueChoiceRequired));
    let silent = world.book.end(change(declared), None).await;
    assert!(refused_as(&silent, RecurrenceError::OverdueChoiceRequired));
}

async fn keeps_them_when_asked<R: Recurrences>(
    world: &World<R>,
    declared: &RecurrenceView,
) -> Outcome<RecurrenceView> {
    let kept = Some(Overdue::Keep);
    let paused = world.book.pause(change(declared), kept).await?;
    let owner = paused.profile().key().owner();
    assert_eq!(world.book.upcoming(owner, 30).await?.len(), 2);
    Ok(paused)
}

async fn skips_them_when_asked<R: Recurrences>(
    world: &World<R>,
    paused: &RecurrenceView,
) -> Outcome<()> {
    let ended = world.book.end(change(paused), Some(Overdue::Skip)).await?;
    let status = ended.profile().recurrence().status();
    assert_eq!(status, RecurrenceStatus::Ended);
    let range = DateRange::new(date("2027-01-01"), date("2027-12-31")).ok_or("range")?;
    let found = world.book.occurrences(ended.profile().key(), range).await?;
    assert_eq!(states(&found), ["skipped", "skipped"]);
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
    an_adjustment_is_kept_and_can_be_removed => adjusted_in_memory, adjusted_on_sqlite;
    a_skip_is_kept_and_can_be_undone => skipped_in_memory, skipped_on_sqlite;
    every_overdue_occurrence_is_skipped_in_one_request => overdue_in_memory, overdue_on_sqlite;
    the_list_has_every_overdue_occurrence_and_the_days_asked_oldest_first
        => listed_in_memory, listed_on_sqlite;
    a_stop_asks_what_happens_to_the_overdue_occurrences => stops_in_memory, stops_on_sqlite;
}
