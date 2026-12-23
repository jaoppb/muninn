//! Reading statements, on both repositories: the list, the suggested account and the due date.

use muninn_cards::adapters::sqlite::SqliteCards;
use muninn_cards::application::{
    AccountPayments, Cards, PageSize, StatementDetail, StatementQuery, StatementSummary,
};

use super::paying::{Accounts, CLOSED_MARCH, MARCH, account, date, pay, paying};
use super::support::{Outcome, ensure, run, store};

async fn the_most_used_account_is_suggested<R>(repository: R) -> Outcome<()>
where
    R: Cards + AccountPayments + Clone,
{
    let paying = paying(repository, Accounts::default()).await?;
    paying.buy(MARCH, 100)?;
    ensure!(
        paying.get(CLOSED_MARCH).await?.suggested().is_none(),
        "none yet"
    )?;
    for from in [1, 1, 5] {
        paying.paid(CLOSED_MARCH, pay(from, 10, None)).await?;
    }
    let found = paying.get(CLOSED_MARCH).await?;
    ensure!(found.suggested() == Some(account(1)), "most used")
}

async fn a_due_date_is_set_for_one_statement<R>(repository: R) -> Outcome<()>
where
    R: Cards + AccountPayments + Clone,
{
    let paying = paying(repository, Accounts::default()).await?;
    let found = paying.get(CLOSED_MARCH).await?;
    let due = |found: &StatementDetail| found.view().summary().dates().due().to_string();
    ensure!(due(&found) == "2026-03-17", "computed")?;
    let target = paying.target(CLOSED_MARCH, found.view().version())?;
    let found = paying.book.change_due(target, date("2026-03-21")?).await?;
    ensure!(due(&found) == "2026-03-21", "as typed, a Saturday")?;
    ensure!(
        due(&paying.get("2026-04-10").await?) == "2026-04-17",
        "only one"
    )
}

async fn statements_are_listed_latest_first<R>(repository: R) -> Outcome<()>
where
    R: Cards + AccountPayments + Clone,
{
    let paying = paying(repository, Accounts::default()).await?;
    paying.buy("2026-01-05", 100)?;
    paying.buy(MARCH, 100)?;
    let size = PageSize::new(2).ok_or("size")?;
    let first = paying
        .book
        .list(paying.key(), StatementQuery::new(size))
        .await?;
    let closings = |found: &[StatementSummary]| {
        let dates = found.iter().map(|item| item.dates().closing().to_string());
        dates.collect::<Vec<_>>()
    };
    // The open statement of April, then the two with purchases.
    ensure!(
        closings(first.items()) == ["2026-04-10", "2026-03-10"],
        "first"
    )?;
    let query = StatementQuery::new(size).after(first.next());
    let second = paying.book.list(paying.key(), query).await?;
    ensure!(closings(second.items()) == ["2026-01-10"], "second")?;
    ensure!(second.next().is_none(), "last")
}

macro_rules! contract {
    ($($behaviour:ident)+) => {
        mod in_memory {
            use super::*;
            use muninn_cards::adapters::memory::MemoryCards;
            $(#[test]
            fn $behaviour() {
                run(super::$behaviour(MemoryCards::default())).unwrap().unwrap();
            })+
        }
        mod on_sqlite {
            use super::*;
            $(#[test]
            fn $behaviour() {
                let cards = SqliteCards::new(store().unwrap());
                run(super::$behaviour(cards)).unwrap().unwrap();
            })+
        }
    };
}

contract!(
    the_most_used_account_is_suggested
    a_due_date_is_set_for_one_statement
    statements_are_listed_latest_first
);
