//! What both repositories must do with one card.

use muninn_cards::application::{CardRefusal, Cards, PageQuery, WriteError};
use muninn_cards::domain::{CardError, CardProfile};
use muninn_core::calendar::Instant;
use muninn_shared::store::read_models::Selection;

use muninn_cards::adapters::sqlite::SqliteCards;

use super::support::{
    Book, Outcome, book, details, edit, ensure, memory, register, request, run, sqlite, store, user,
};

fn archived(result: &Result<CardProfile, CardRefusal>) -> Outcome<()> {
    let held = matches!(result, Err(CardRefusal::State(CardError::Archived)));
    ensure!(held, "the archived card accepted a change")
}

async fn a_registered_card_reads_back<R: Cards>(book: Book<R>) -> Outcome<()> {
    let registered = register(&book, user(), "Roxinho").await?;
    let read = book.get(registered.key()).await?;
    ensure!(read == registered, "not stored")
}

async fn an_id_is_used_once<R: Cards>(book: Book<R>) -> Outcome<()> {
    let first = register(&book, user(), "Roxinho").await?.key();
    for owner in [first.owner(), user()] {
        let again = request(owner, first.card_id());
        let result = book.register(again, details("Outro")?.into()).await;
        let taken = matches!(result, Err(CardRefusal::Write(WriteError::IdTaken)));
        ensure!(taken, "the id was used twice")?;
    }
    Ok(())
}

async fn an_edit_is_stored_and_advances_the_version<R: Cards>(book: Book<R>) -> Outcome<()> {
    let registered = register(&book, user(), "Roxinho").await?;
    let edited = book.edit(edit(&registered), details("Black")?).await?;
    let read = book.get(registered.key()).await?;
    ensure!(read == edited, "not stored")?;
    ensure!(read.card().details().name().as_str() == "Black", "old name")?;
    ensure!(read.version().get().get() == 2, "not one event")
}

async fn the_same_values_again_record_nothing<R: Cards>(book: Book<R>) -> Outcome<()> {
    let registered = register(&book, user(), "Roxinho").await?;
    let same = book.edit(edit(&registered), details(" Roxinho ")?).await?;
    ensure!(same == registered, "the card changed")?;
    ensure!(book.get(registered.key()).await? == registered, "an event")
}

async fn an_archived_card_is_readable_and_final<R: Cards>(book: Book<R>) -> Outcome<()> {
    let registered = register(&book, user(), "Roxinho").await?;
    let closed = book.archive(edit(&registered)).await?;
    let since = Some(Instant::from_unix_millis(1_000));
    ensure!(closed.archived_at() == since, "not dated")?;
    ensure!(book.get(registered.key()).await? == closed, "not read")?;
    archived(&book.edit(edit(&closed), details("Black")?).await)?;
    archived(&book.archive(edit(&closed)).await)
}

async fn a_change_to_an_old_version_is_refused<R: Cards>(book: Book<R>) -> Outcome<()> {
    let registered = register(&book, user(), "Roxinho").await?;
    book.edit(edit(&registered), details("Black")?).await?;
    let results = [
        book.edit(edit(&registered), details("Outro")?).await,
        book.archive(edit(&registered)).await,
    ];
    let stale = |result: &Result<CardProfile, CardRefusal>| {
        matches!(result, Err(CardRefusal::Write(WriteError::Stale)))
    };
    ensure!(results.iter().all(stale), "a stale change went through")
}

#[test]
fn a_rebuild_gives_the_same_cards() {
    let store = store().unwrap();
    let book = book(SqliteCards::new(store.clone()));
    let ana = user();
    run(async {
        let first = register(&book, ana, "Um").await.unwrap();
        let wanted = details("Dois").unwrap();
        let edited = book.edit(edit(&first), wanted).await.unwrap();
        book.archive(edit(&edited)).await.unwrap();
        register(&book, ana, "Outra").await.unwrap();
        let before = book.list(ana, PageQuery::default()).await.unwrap();
        store.rebuild(&Selection::All).await.unwrap();
        let after = book.list(ana, PageQuery::default()).await.unwrap();
        assert_eq!(after, before);
    })
    .unwrap();
}

macro_rules! contract {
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

contract!(
    a_registered_card_reads_back
    an_id_is_used_once
    an_edit_is_stored_and_advances_the_version
    the_same_values_again_record_nothing
    an_archived_card_is_readable_and_final
    a_change_to_an_old_version_is_refused
);
