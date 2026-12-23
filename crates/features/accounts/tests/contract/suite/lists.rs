//! Lists are newest first, paged by cursor, and keep archived accounts.

use muninn_accounts::application::{Accounts, PageQuery, PageSize};
use muninn_accounts::domain::AccountState;

use super::support::{Book, Outcome, asking, edit, ensure, memory, open, run, sqlite, user};

async fn pages_hold_every_account_newest_first<R: Accounts>(book: Book<R>) -> Outcome<()> {
    let ana = user();
    let first = open(&book, ana, "Um").await?;
    let second = open(&book, ana, "Dois").await?;
    open(&book, user(), "Alheia").await?;
    let first = book.archive(edit(&first)).await?;
    let one = PageSize::new(1).ok_or("size")?;
    let page = book.list(asking(ana), PageQuery::new(one)).await?;
    ensure!(page.items() == [second.clone()], "the newest first")?;
    let cursor = page.next();
    ensure!(
        cursor == Some(second.profile().key().account_id()),
        "cursor"
    )?;
    let rest = book
        .list(asking(ana), PageQuery::new(one).after(cursor))
        .await?;
    ensure!(rest.items() == [first.clone()], "then the older one")?;
    ensure!(rest.next().is_none(), "no more")?;
    let state = first.profile().account().state();
    ensure!(state == AccountState::Archived, "archived ones are listed")
}

#[test]
fn lists_in_memory() {
    run(pages_hold_every_account_newest_first(memory()))
        .unwrap()
        .unwrap();
}

#[test]
fn lists_on_sqlite() {
    run(pages_hold_every_account_newest_first(sqlite().unwrap()))
        .unwrap()
        .unwrap();
}
