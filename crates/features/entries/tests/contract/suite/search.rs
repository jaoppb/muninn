//! What both repositories must do when a list of tags, places or sources is searched.

use muninn_core::ids::UserId;
use muninn_entries::adapters::memory::MemoryItems;
use muninn_entries::adapters::sqlite::SqliteItems;
use muninn_entries::application::{Filter, ItemBook, ItemRepository, PageQuery, PageSize};
use muninn_entries::domain::{ItemKind, ItemState, PlaceKind, SearchKey, SourceKind};

use super::kinds;
use super::support::{Outcome, ensure, memory, run, sqlite, user};

fn searching<I: Copy>(text: &str) -> PageQuery<I> {
    PageQuery::default().matching(SearchKey::parse(text))
}

async fn names<R: ItemRepository>(
    book: &ItemBook<R>,
    owner: UserId,
    query: PageQuery<<R::Kind as ItemKind>::ItemId>,
) -> Outcome<String> {
    let page = book.list(owner, query).await?;
    let names: Vec<_> = page
        .items()
        .iter()
        .map(|item| item.name().as_str())
        .collect();
    Ok(names.join(", "))
}

/// Three items, the oldest one archived.
async fn three<R: ItemRepository>(book: &ItemBook<R>, owner: UserId) -> Outcome<()> {
    let oldest = kinds::create(book, owner, "Padaria São João").await?;
    book.archive(kinds::edit(&oldest)).await?;
    kinds::create(book, owner, "Feira").await?;
    kinds::create(book, owner, "São João Posto").await?;
    Ok(())
}

async fn part_of_a_name_is_found_ignoring_case_accents_and_spaces<R: ItemRepository>(
    book: ItemBook<R>,
) -> Outcome<()> {
    let ana = user();
    three(&book, ana).await?;
    let found = names(&book, ana, searching("  SAO   joao ")).await?;
    ensure!(found == "São João Posto, Padaria São João", &found)?;
    let none = names(&book, ana, searching("joao sao")).await?;
    ensure!(none.is_empty(), &none)?;
    let literal = names(&book, ana, searching("%")).await?;
    ensure!(literal.is_empty(), &literal)
}

async fn a_search_keeps_to_the_state_and_the_pages<R: ItemRepository>(
    book: ItemBook<R>,
) -> Outcome<()> {
    let ana = user();
    three(&book, ana).await?;
    let size = PageSize::new(1).ok_or("size")?;
    let active = PageQuery::new(Filter::Only(ItemState::Active), size);
    let active = active.matching(SearchKey::parse("joao"));
    let found = names(&book, ana, active).await?;
    ensure!(found == "São João Posto", &found)?;
    let query = PageQuery::new(Filter::All, size).matching(SearchKey::parse("joao"));
    let first = book.list(ana, query.clone()).await?;
    let rest = book.list(ana, query.after(first.next())).await?;
    ensure!(rest.next().is_none(), "a third page")?;
    let last = rest.items().iter().map(|item| item.name().as_str());
    ensure!(last.eq(["Padaria São João"]), "the second page")
}

async fn a_search_never_finds_what_another_person_has<R: ItemRepository>(
    book: ItemBook<R>,
) -> Outcome<()> {
    let ana = user();
    three(&book, ana).await?;
    let found = names(&book, user(), searching("joao")).await?;
    ensure!(found.is_empty(), &found)
}

macro_rules! contract {
    ($kinds:ident, $memory:expr, $sqlite:expr, $($behaviour:ident)+) => {
        mod $kinds {
            mod in_memory {
                use super::super::*;
                $(#[test]
                fn $behaviour() {
                    run(super::super::$behaviour($memory)).unwrap().unwrap();
                })+
            }
            mod on_sqlite {
                use super::super::*;
                $(#[test]
                fn $behaviour() {
                    let book = $sqlite;
                    run(super::super::$behaviour(book)).unwrap().unwrap();
                })+
            }
        }
    };
}

macro_rules! every_kind {
    ($($behaviour:ident)+) => {
        contract!(tags, memory(), sqlite().unwrap(), $($behaviour)+);
        contract!(
            places,
            kinds::book(MemoryItems::<PlaceKind>::default()),
            on_disk::<PlaceKind>(),
            $($behaviour)+
        );
        contract!(
            sources,
            kinds::book(MemoryItems::<SourceKind>::default()),
            on_disk::<SourceKind>(),
            $($behaviour)+
        );
    };
}

fn on_disk<K: muninn_entries::adapters::sqlite::SqliteKind>() -> ItemBook<SqliteItems<K>> {
    let store = run(kinds::store()).unwrap().unwrap();
    kinds::book(SqliteItems::new(store))
}

every_kind!(
    part_of_a_name_is_found_ignoring_case_accents_and_spaces
    a_search_keeps_to_the_state_and_the_pages
    a_search_never_finds_what_another_person_has
);
