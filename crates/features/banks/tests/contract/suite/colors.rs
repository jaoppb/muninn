//! What both repositories must do with the color of a bank.

use muninn_banks::application::{BankRefusal, Banks, Edit, WriteError};
use muninn_banks::domain::{BankId, BankProfile, Color};
use muninn_core::event_store::{Cause, StreamVersion};
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::testing::isolation::{Subject, check};
use muninn_shared::ids::UuidV7Ids;

use super::support::{Book, Outcome, all, create, edit, memory, request, run, sqlite, user};
use muninn_banks::application::PageQuery;

fn color(key: &str) -> Option<Color> {
    Color::parse(key).ok()
}

async fn changed_and_cleared<R: Banks>(book: Book<R>) -> Outcome<()> {
    let owner = user();
    let made = create(&book, owner, "Mine").await?;
    assert_eq!(made.color(), None);
    let tinted = book.change_color(edit(&made), color("teal")).await?;
    assert_eq!(tinted.color(), color("teal"));
    cleared(&book, &tinted).await
}

async fn cleared<R: Banks>(book: &Book<R>, tinted: &BankProfile) -> Outcome<()> {
    let key = tinted.key();
    let found = book.get(request(key.owner(), key.bank_id())).await?;
    assert_eq!(found, *tinted);
    let cleared = book.change_color(edit(tinted), None).await?;
    assert_eq!(cleared.color(), None);
    Ok(())
}

async fn the_same_color_records_nothing<R: Banks>(book: Book<R>) -> Outcome<()> {
    let made = create(&book, user(), "Mine").await?;
    let tinted = book.change_color(edit(&made), color("red")).await?;
    let same = book.change_color(edit(&tinted), color("red")).await?;
    assert_eq!(same, tinted);
    Ok(())
}

async fn an_archived_bank_changes_its_color<R: Banks>(book: Book<R>) -> Outcome<()> {
    let made = create(&book, user(), "Mine").await?;
    let archived = book.archive(edit(&made)).await?;
    let tinted = book.change_color(edit(&archived), color("blue")).await?;
    assert_eq!(tinted.color(), color("blue"));
    assert_eq!(tinted.state(), archived.state());
    Ok(())
}

async fn a_stale_change_of_color_is_refused<R: Banks>(book: Book<R>) -> Outcome<()> {
    let made = create(&book, user(), "Mine").await?;
    book.change_color(edit(&made), color("blue")).await?;
    let stale = book.change_color(edit(&made), color("pink")).await;
    assert!(matches!(stale, Err(BankRefusal::Write(WriteError::Stale))));
    Ok(())
}

struct Tinted<R>(Book<R>);

impl<R: Banks> Subject for Tinted<R> {
    type Key = BankId;
    type Answer = Result<BankProfile, String>;

    async fn create(&self, owner: UserId) -> Result<BankId, Cause> {
        let made = create(&self.0, owner, "Roxinho").await?;
        Ok(made.key().bank_id())
    }

    fn missing(&self) -> BankId {
        UuidV7Ids.generate()
    }

    async fn read(&self, actor: UserId, record: BankId) -> Result<Self::Answer, Cause> {
        let found = self.0.get(request(actor, record)).await;
        Ok(found.map_err(|refusal| refusal.to_string()))
    }

    async fn change(&self, actor: UserId, record: BankId) -> Result<Self::Answer, Cause> {
        let found = self.0.get(request(actor, record)).await;
        let seen = found.map_or(StreamVersion::FIRST, |found| found.version());
        let change = Edit::new(request(actor, record), seen);
        let changed = self.0.change_color(change, color("pink")).await;
        Ok(changed.map_err(|refusal| refusal.to_string()))
    }

    async fn list(&self, actor: UserId) -> Result<Vec<BankId>, Cause> {
        let found = all(&self.0, actor, PageQuery::default()).await?;
        Ok(found.iter().map(|bank| bank.key().bank_id()).collect())
    }
}

async fn a_person_cannot_read_or_change_anothers_color<R: Banks>(book: Book<R>) -> Outcome<()> {
    Ok(check(&Tinted(book), user(), user()).await?)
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
                let book = sqlite().unwrap();
                run(super::$behaviour(book)).unwrap().unwrap();
            })+
        }
    };
}

contract!(
    changed_and_cleared
    the_same_color_records_nothing
    an_archived_bank_changes_its_color
    a_stale_change_of_color_is_refused
    a_person_cannot_read_or_change_anothers_color
);
