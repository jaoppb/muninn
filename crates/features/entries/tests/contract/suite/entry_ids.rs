//! Ids are unique per kind, as streams are: an income and an expense may share one, and neither
//! writes over or shows the other. Only SQLite holds both kinds in one place.

use muninn_core::money::Currency;
use muninn_entries::application::{AccountStanding, EntryRefusal, WriteError};
use muninn_entries::domain::{EntryDetails, EntryKey, EntryProfile, ExpenseKind, IncomeKind};
use muninn_shared::store::read_models::Selection;

use super::entry_behaviours::edit;
use super::entry_support::{
    Person, Sqlite, SqliteIn, incomes_over, request, spent, sqlite_over, store,
};
use super::support::{Outcome, ensure, run};

/// Both books over one database, and an expense of `ana`'s already in it.
struct Shared {
    expenses: Sqlite,
    incomes: SqliteIn,
    ana: Ana,
    spent: EntryProfile<ExpenseKind>,
}

/// `ana` as each book knows her: the same account, with a place or with a source.
#[derive(Clone, Copy)]
struct Ana {
    paying: Person,
    earning: Person,
}

async fn known_to_both(expenses: &Sqlite, incomes: &SqliteIn) -> Outcome<Ana> {
    let paying = expenses.person().await?;
    let earning = Person {
        counterparty: incomes.counterparty(paying.owner).await?,
        ..paying
    };
    let standing = AccountStanding::open(Currency::BRL);
    incomes.accounts.set(earning, standing);
    Ok(Ana { paying, earning })
}

async fn shared(expenses: Sqlite, incomes: SqliteIn) -> Outcome<Shared> {
    let ana = known_to_both(&expenses, &incomes).await?;
    let details = spent(ana.paying, 100, "2026-02-01")?;
    let spent = expenses.register(ana.paying, details).await?;
    Ok(Shared {
        expenses,
        incomes,
        ana,
        spent,
    })
}

impl Shared {
    /// `person` registers an income under the id of the expense.
    async fn earn_under_the_same_id(
        &self,
        person: Person,
        minor_units: i64,
    ) -> Outcome<EntryProfile<IncomeKind>> {
        let details: EntryDetails<IncomeKind> = spent(person, minor_units, "2026-02-02")?;
        let same = request(person.owner, self.spent.key().entry_id());
        Ok(self.incomes.entries.register(same, details).await?)
    }

    async fn the_expense_is_as_it_was(&self) -> Outcome<()> {
        let read = self.expenses.entries.get(self.spent.key()).await?;
        ensure!(read == self.spent, "the expense changed")?;
        let moved = self.expenses.moved(self.ana.paying).await?;
        ensure!(moved == -100, "its sum moved")
    }
}

async fn anas_own_id(world: Shared) -> Outcome<()> {
    let ana = world.ana.earning;
    let earned = world.earn_under_the_same_id(ana, 7).await?;
    ensure!(world.expenses.moved(ana).await? == -93, "not both count")?;
    let amended = spent(ana, 9, "2026-02-03")?;
    let amended = world.incomes.entries.amend(edit(&earned), amended).await?;
    world.incomes.entries.void(edit(&amended)).await?;
    world.the_expense_is_as_it_was().await
}

/// Neither `ana` sees the income of `bia` nor `bia` the expense of `ana`.
async fn neither_is_shown(world: &Shared, bia: Person) -> Outcome<()> {
    let entry_id = world.spent.key().entry_id();
    let hers = EntryKey::new(bia.owner, entry_id);
    let hers = world.expenses.entries.get(hers).await;
    let his = EntryKey::new(world.ana.paying.owner, entry_id);
    let his = world.incomes.entries.get(his).await;
    let hidden = [hers.err(), his.err()];
    let unknown = |refusal: &Option<EntryRefusal>| matches!(refusal, Some(EntryRefusal::Unknown));
    ensure!(
        hidden.iter().all(unknown),
        "another person's entry is shown"
    )
}

async fn another_persons_id(world: Shared) -> Outcome<()> {
    let bia = world.incomes.person().await?;
    let earned = world.earn_under_the_same_id(bia, 7).await?;
    world.the_expense_is_as_it_was().await?;
    neither_is_shown(&world, bia).await?;
    world.incomes.entries.void(edit(&earned)).await?;
    world.the_expense_is_as_it_was().await
}

/// The reverse: an income first, then an expense of another person under its id.
async fn an_expense_under_an_incomes_id(world: Shared) -> Outcome<()> {
    let bia = world.incomes.person().await?;
    let details: EntryDetails<IncomeKind> = spent(bia, 50, "2026-02-01")?;
    let earned = world.incomes.register(bia, details).await?;
    let cai = world.expenses.person().await?;
    let same = request(cai.owner, earned.key().entry_id());
    let details = spent(cai, 3, "2026-02-01")?;
    let bought = world.expenses.entries.register(same, details).await?;
    world.expenses.entries.void(edit(&bought)).await?;
    let read = world.incomes.entries.get(earned.key()).await?;
    ensure!(read == earned, "the income changed")?;
    ensure!(world.incomes.moved(bia).await? == 50, "its sum moved")
}

async fn within_a_kind_it_is_refused(world: Shared) -> Outcome<()> {
    let bia = world.incomes.person().await?;
    let again = request(bia.owner, world.spent.key().entry_id());
    let details = spent(bia, 1, "2026-02-01")?;
    let result = world.expenses.entries.register(again, details).await;
    let taken = matches!(result, Err(EntryRefusal::Write(WriteError::IdTaken)));
    ensure!(taken, "another person took over the id")?;
    world.the_expense_is_as_it_was().await
}

macro_rules! on_one_database {
    ($($behaviour:ident)+) => {
        mod on_one_database {
            use super::*;
            $(#[test]
            fn $behaviour() {
                let store = store().unwrap();
                run(async {
                    let world = shared(sqlite_over(&store), incomes_over(&store)).await.unwrap();
                    super::$behaviour(world).await.unwrap();
                })
                .unwrap();
            })+
        }
    };
}

on_one_database!(
    anas_own_id
    another_persons_id
    an_expense_under_an_incomes_id
    within_a_kind_it_is_refused
);

#[test]
fn a_rebuild_keeps_the_two_apart() {
    let store = store().unwrap();
    run(async {
        let world = shared(sqlite_over(&store), incomes_over(&store))
            .await
            .unwrap();
        let earned = world.earn_under_the_same_id(world.ana.earning, 7);
        let earned = earned.await.unwrap();
        store.rebuild(&Selection::All).await.unwrap();
        let read = world.incomes.entries.get(earned.key()).await.unwrap();
        assert_eq!(read, earned);
        let read = world.expenses.entries.get(world.spent.key()).await.unwrap();
        assert_eq!(read, world.spent);
    })
    .unwrap();
}
