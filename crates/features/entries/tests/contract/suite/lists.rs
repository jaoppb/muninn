//! What both repositories must do when listing.

use muninn_core::ids::UserId;
use muninn_entries::application::{Filter, PageQuery, PageSize, TagBook, Tags};
use muninn_entries::domain::TagState;

use super::behaviours::{contract, edit};
use super::support::{Outcome, create, ensure, memory, run, sqlite, user};

/// Three tags, the middle one archived.
async fn three<R: Tags>(book: &TagBook<R>, owner: UserId) -> Outcome<()> {
    create(book, owner, "Um").await?;
    let two = create(book, owner, "Dois").await?;
    book.archive(edit(&two)).await?;
    create(book, owner, "Três").await?;
    Ok(())
}

async fn names<R: Tags>(book: &TagBook<R>, owner: UserId, filter: Filter) -> Outcome<String> {
    let query = PageQuery::new(filter, PageSize::default());
    let page = book.list(owner, query).await?;
    let items = page.items().iter();
    let names: Vec<_> = items.map(|tag| tag.name().as_str()).collect();
    Ok(names.join(" "))
}

async fn a_list_is_newest_first_and_filtered_by_state<R: Tags>(book: TagBook<R>) -> Outcome<()> {
    let ana = user();
    three(&book, ana).await?;
    let all = names(&book, ana, Filter::All).await?;
    ensure!(all == "Três Dois Um", &all)?;
    let active = names(&book, ana, Filter::Only(TagState::Active)).await?;
    ensure!(active == "Três Um", &active)?;
    let archived = names(&book, ana, Filter::Only(TagState::Archived)).await?;
    ensure!(archived == "Dois", &archived)
}

async fn a_list_pages_by_cursor<R: Tags>(book: TagBook<R>) -> Outcome<()> {
    let ana = user();
    three(&book, ana).await?;
    let size = PageSize::new(2).ok_or("size")?;
    let query = PageQuery::new(Filter::All, size);
    let first = book.list(ana, query.clone()).await?;
    ensure!(first.items().len() == 2 && first.next().is_some(), "first")?;
    let rest = book.list(ana, query.after(first.next())).await?;
    ensure!(rest.items().len() == 1 && rest.next().is_none(), "rest")?;
    let exact = PageQuery::new(Filter::All, PageSize::new(3).ok_or("size")?);
    let whole = book.list(ana, exact).await?;
    ensure!(whole.next().is_none(), "a full last page has no next")
}

contract!(
    a_list_is_newest_first_and_filtered_by_state
    a_list_pages_by_cursor
);
