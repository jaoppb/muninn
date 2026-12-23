//! What both repositories must do with expenses.

use muninn_core::event_store::StreamVersion;
use muninn_entries::application::{
    AccountFlows, EntryEdit, EntryRefusal, EntryRepository, ItemRepository, WriteError,
};
use muninn_entries::domain::{
    EntryError, EntryProfile, EntryState, ExpenseKind, PlaceKind, TagKind,
};

use super::entry_support::{Person, World, memory, request, spent, sqlite};
use super::support::{Outcome, ensure, run};

pub(super) fn edit(entry: &EntryProfile<ExpenseKind>) -> EntryEdit {
    let key = entry.key();
    EntryEdit::new(request(key.owner(), key.entry_id()), entry.version())
}

async fn moved_is<R, P, T, F>(
    world: &World<R, P, T, F>,
    person: Person,
    expected: i64,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    let moved = world.moved(person).await?;
    ensure!(moved == expected, "the sum is off")
}

async fn the_sum_counts_from_the_date_asked<R, P, T, F>(world: World<R, P, T, F>) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    let ana = world.person().await?;
    world
        .register(ana, spent(ana, 1_000, "2026-02-01")?)
        .await?;
    world.register(ana, spent(ana, 500, "2099-01-01")?).await?;
    world.register(ana, spent(ana, 70, "2025-12-31")?).await?;
    moved_is(&world, ana, -1_500).await
}

async fn the_sum_follows_amend_and_void<R, P, T, F>(world: World<R, P, T, F>) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    let ana = world.person().await?;
    let first = world
        .register(ana, spent(ana, 1_000, "2026-02-01")?)
        .await?;
    let amended = spent(ana, 300, "2026-02-01")?;
    let amended = world.expenses.amend(edit(&first), amended).await?;
    moved_is(&world, ana, -300).await?;
    world.expenses.void(edit(&amended)).await?;
    moved_is(&world, ana, 0).await
}

async fn a_voided_expense_is_read_and_takes_no_change<R, P, T, F>(
    world: World<R, P, T, F>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    let ana = world.person().await?;
    let first = world
        .register(ana, spent(ana, 1_000, "2026-02-01")?)
        .await?;
    let voided = world.expenses.void(edit(&first)).await?;
    ensure!(voided.entry().state() == EntryState::Voided, "not voided")?;
    ensure!(
        world.expenses.get(first.key()).await? == voided,
        "not stored"
    )?;
    let again = world.expenses.void(edit(&voided)).await;
    let amended = world
        .expenses
        .amend(edit(&voided), spent(ana, 5, "2026-02-01")?)
        .await;
    ensure!(
        is_voided(&again) && is_voided(&amended),
        "a voided expense changed"
    )
}

fn is_voided(result: &Result<EntryProfile<ExpenseKind>, EntryRefusal>) -> bool {
    matches!(result, Err(EntryRefusal::State(EntryError::Voided)))
}

async fn the_same_values_record_nothing_and_old_versions_are_refused<R, P, T, F>(
    world: World<R, P, T, F>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    let ana = world.person().await?;
    let details = spent(ana, 1_000, "2026-02-01")?;
    let first = world.register(ana, details.clone()).await?;
    let same = world.expenses.amend(edit(&first), details).await?;
    ensure!(
        same.version() == StreamVersion::FIRST,
        "an event was recorded"
    )?;
    let changed = spent(ana, 2, "2026-02-01")?;
    world.expenses.amend(edit(&first), changed).await?;
    let stale = world.expenses.void(edit(&first)).await;
    let held = matches!(stale, Err(EntryRefusal::Write(WriteError::Stale)));
    ensure!(held, "a stale change went through")
}

async fn an_id_is_used_once<R, P, T, F>(world: World<R, P, T, F>) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    let ana: Person = world.person().await?;
    let bia = world.person().await?;
    let first = world.register(ana, spent(ana, 1, "2026-02-01")?).await?;
    for person in [ana, bia] {
        let again = request(person.owner, first.key().entry_id());
        let details = spent(person, 1, "2026-02-01")?;
        let result = world.expenses.register(again, details).await;
        let taken = matches!(result, Err(EntryRefusal::Write(WriteError::IdTaken)));
        ensure!(taken, "the id was used twice")?;
    }
    Ok(())
}

/// The amendment takes the money and the tags to what it says now.
async fn an_amendment_moves_the_money_and_replaces_the_tags<R, P, T, F>(
    world: World<R, P, T, F>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    let ana = world.person().await?;
    let first = world.register(ana, spent(ana, 10, "2026-02-01")?).await?;
    let elsewhere = Person {
        tag: world.tag(ana.owner).await?,
        ..world.with_another_account(ana)
    };
    let moved = spent(elsewhere, 10, "2026-02-01")?;
    let amended = world.expenses.amend(edit(&first), moved).await?;
    ensure!(
        world.expenses.get(first.key()).await? == amended,
        "not stored"
    )?;
    moved_is(&world, ana, 0).await?;
    moved_is(&world, elsewhere, -10).await
}

macro_rules! entry_contract {
    ($($behaviour:ident)+) => {
        mod in_memory {
            use super::*;
            $(#[test]
            fn $behaviour() {
                run(super::$behaviour(memory())).unwrap().unwrap();
            })+
        }
        mod on_sqlite {
            use super::*;
            $(#[test]
            fn $behaviour() {
                run(super::$behaviour(sqlite().unwrap())).unwrap().unwrap();
            })+
        }
    };
}

pub(super) use entry_contract;

entry_contract!(
    the_sum_counts_from_the_date_asked
    the_sum_follows_amend_and_void
    a_voided_expense_is_read_and_takes_no_change
    the_same_values_record_nothing_and_old_versions_are_refused
    an_id_is_used_once
    an_amendment_moves_the_money_and_replaces_the_tags
);
