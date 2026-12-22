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

async fn the_sum_follows_every_change<R, P, T, F>(world: World<R, P, T, F>) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    let ana = world.person().await?;
    let first = world.register(ana, spent(ana, 1_000, "2026-02-01")?).await?;
    world.register(ana, spent(ana, 500, "2099-01-01")?).await?;
    world.register(ana, spent(ana, 70, "2025-12-31")?).await?;
    ensure!(world.moved(ana).await? == -1_500, "registered")?;
    let amended = spent(ana, 300, "2026-02-01")?;
    let amended = world.expenses.amend(edit(&first), amended).await?;
    ensure!(world.moved(ana).await? == -800, "amended")?;
    world.expenses.void(edit(&amended)).await?;
    ensure!(world.moved(ana).await? == -500, "voided")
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
    let first = world.register(ana, spent(ana, 1_000, "2026-02-01")?).await?;
    let voided = world.expenses.void(edit(&first)).await?;
    ensure!(voided.entry().state() == EntryState::Voided, "not voided")?;
    ensure!(world.expenses.get(first.key()).await? == voided, "not stored")?;
    let again = world.expenses.void(edit(&voided)).await;
    let amended = world
        .expenses
        .amend(edit(&voided), spent(ana, 5, "2026-02-01")?)
        .await;
    for refused in [again, amended] {
        let held = matches!(refused, Err(EntryRefusal::State(EntryError::Voided)));
        ensure!(held, "a voided expense changed")?;
    }
    Ok(())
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
    ensure!(same.version() == StreamVersion::FIRST, "an event was recorded")?;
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
    the_sum_follows_every_change
    a_voided_expense_is_read_and_takes_no_change
    the_same_values_record_nothing_and_old_versions_are_refused
    an_id_is_used_once
);
