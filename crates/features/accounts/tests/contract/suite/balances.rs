//! The balance is the opening balance and the movements from the opening date on.

use muninn_accounts::adapters::memory::MemoryAccounts;
use muninn_accounts::adapters::sqlite::SqliteAccounts;
use muninn_accounts::application::{Accounts, PageQuery};
use muninn_accounts::domain::BankAccountId;
use muninn_shared::store::read_models::Selection;

use super::support::{
    Ledger, Movement, Outcome, asking, book, day, edit, ensure, name, open, opening, run, seen,
    store, user,
};

/// A movement before the opening date, one on it and one long after.
fn record(ledger: &Ledger, account: BankAccountId) -> Outcome<()> {
    let movements = [
        ("2026-02-28", 9_000),
        ("2026-03-01", -300),
        ("2027-01-01", 50),
    ];
    for (date, minor_units) in movements {
        let date = day(date)?;
        ledger.record(Movement {
            account,
            date,
            minor_units,
        });
    }
    Ok(())
}

async fn movements_count_from_the_opening_date<R: Accounts>(accounts: R) -> Outcome<()> {
    let ledger = Ledger::default();
    let book = book(accounts, ledger.clone());
    let ana = user();
    let opened = open(&book, ana, "Conta").await?;
    let account = opened.profile().key().account_id();
    record(&ledger, account)?;
    let found = book.get(seen(opened.profile().key())).await?;
    ensure!(
        found.balance().minor_units() == 750,
        "from the opening date"
    )?;
    let page = book.list(asking(ana), PageQuery::default()).await?;
    ensure!(page.items() == [found.clone()], "the list differs")?;
    let wanted = opening(1_000, "2026-02-28")?;
    let corrected = book.correct_opening(edit(&found), wanted).await?;
    ensure!(corrected.balance().minor_units() == 9_750, "the new date")
}

#[test]
fn balances_in_memory() {
    run(movements_count_from_the_opening_date(
        MemoryAccounts::default(),
    ))
    .unwrap()
    .unwrap();
}

#[test]
fn balances_on_sqlite() {
    let accounts = SqliteAccounts::new(store().unwrap());
    run(movements_count_from_the_opening_date(accounts))
        .unwrap()
        .unwrap();
}

#[test]
fn a_rebuild_gives_the_same_accounts_and_balances() {
    let store = store().unwrap();
    let book = book(SqliteAccounts::new(store.clone()), Ledger::default());
    let ana = user();
    run(async {
        let first = open(&book, ana, "Conta").await.unwrap();
        let renamed = book.rename(edit(&first), name("Nova").unwrap()).await;
        let wanted = opening(-42, "2026-01-01").unwrap();
        let corrected = book.correct_opening(edit(&renamed.unwrap()), wanted).await;
        book.archive(edit(&corrected.unwrap())).await.unwrap();
        open(&book, ana, "Outra").await.unwrap();
        let before = book.list(asking(ana), PageQuery::default()).await.unwrap();
        store.rebuild(&Selection::All).await.unwrap();
        let after = book.list(asking(ana), PageQuery::default()).await.unwrap();
        assert_eq!(after, before);
    })
    .unwrap();
}
