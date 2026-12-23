//! Lists are newest first, paged by cursor, and keep archived cards.

use muninn_cards::application::{Cards, PageQuery, PageSize};
use muninn_cards::domain::CardState;

use super::support::{Book, Outcome, edit, ensure, memory, register, run, sqlite, user};

async fn pages_hold_every_card_newest_first<R: Cards>(book: Book<R>) -> Outcome<()> {
    let ana = user();
    let first = register(&book, ana, "Um").await?;
    let second = register(&book, ana, "Dois").await?;
    register(&book, user(), "Alheio").await?;
    let first = book.archive(edit(&first)).await?;
    let one = PageSize::new(1).ok_or("size")?;
    let page = book.list(ana, PageQuery::new(one)).await?;
    ensure!(page.items() == [second.clone()], "the newest first")?;
    let cursor = page.next();
    ensure!(cursor == Some(second.key().card_id()), "cursor")?;
    let rest = book.list(ana, PageQuery::new(one).after(cursor)).await?;
    ensure!(rest.items() == [first.clone()], "then the older one")?;
    ensure!(rest.next().is_none(), "no more")?;
    ensure!(
        first.card().state() == CardState::Archived,
        "archived ones are listed"
    )
}

#[test]
fn lists_in_memory() {
    run(pages_hold_every_card_newest_first(memory()))
        .unwrap()
        .unwrap();
}

#[test]
fn lists_on_sqlite() {
    run(pages_hold_every_card_newest_first(sqlite().unwrap()))
        .unwrap()
        .unwrap();
}
