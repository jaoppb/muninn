//! What both repositories must do with the color of a card.

use muninn_cards::application::{CardRefusal, Cards, Edit, PageQuery, WriteError};
use muninn_cards::domain::{CardKey, CardProfile, Color, CreditCardId, Registration};
use muninn_core::event_store::{Cause, StreamVersion};
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::testing::isolation::{Subject, check};
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::read_models::Selection;

use muninn_cards::adapters::sqlite::SqliteCards;

use super::support::{
    Book, Outcome, book, details, edit, ensure, memory, request, run, sqlite, store, user,
};

fn color(key: &str) -> Option<Color> {
    Color::parse(key).ok()
}

async fn tinted<R: Cards>(
    book: &Book<R>,
    owner: UserId,
    color: Option<Color>,
) -> Outcome<CardProfile> {
    let card_id: CreditCardId = UuidV7Ids.generate();
    let registration = Registration::from(details("Roxinho")?).tinted(color);
    Ok(book.register(request(owner, card_id), registration).await?)
}

fn color_of(found: &CardProfile) -> Option<Color> {
    found.card().color()
}

async fn a_color_is_kept_from_the_registration<R: Cards>(book: Book<R>) -> Outcome<()> {
    let teal = tinted(&book, user(), color("teal")).await?;
    ensure!(color_of(&teal) == color("teal"), "not answered")?;
    ensure!(book.get(teal.key()).await? == teal, "not stored")?;
    let plain = tinted(&book, user(), None).await?;
    ensure!(
        color_of(&book.get(plain.key()).await?).is_none(),
        "a color appeared"
    )
}

async fn a_color_is_changed_and_cleared<R: Cards>(book: Book<R>) -> Outcome<()> {
    let first = tinted(&book, user(), None).await?;
    let reddened = book.change_color(edit(&first), color("red")).await?;
    ensure!(color_of(&reddened) == color("red"), "not changed")?;
    ensure!(book.get(first.key()).await? == reddened, "not stored")?;
    let cleared = book.change_color(edit(&reddened), None).await?;
    ensure!(color_of(&cleared).is_none(), "not cleared")?;
    ensure!(
        book.get(first.key()).await? == cleared,
        "not stored cleared"
    )
}

async fn the_same_color_records_nothing<R: Cards>(book: Book<R>) -> Outcome<()> {
    let first = tinted(&book, user(), color("red")).await?;
    let same = book.change_color(edit(&first), color("red")).await?;
    ensure!(same == first, "an identical color changed it")?;
    ensure!(book.get(first.key()).await? == first, "an event")
}

async fn an_edit_keeps_the_color<R: Cards>(book: Book<R>) -> Outcome<()> {
    let first = tinted(&book, user(), color("red")).await?;
    let edited = book.edit(edit(&first), details("Black")?).await?;
    ensure!(color_of(&edited) == color("red"), "lost")?;
    ensure!(book.get(first.key()).await? == edited, "not stored")
}

async fn an_archived_card_can_change_its_color<R: Cards>(book: Book<R>) -> Outcome<()> {
    let first = tinted(&book, user(), None).await?;
    let archived = book.archive(edit(&first)).await?;
    let changed = book.change_color(edit(&archived), color("blue")).await?;
    ensure!(color_of(&changed) == color("blue"), "not changed")?;
    ensure!(book.get(first.key()).await? == changed, "not stored")
}

async fn a_stale_change_of_color_is_refused<R: Cards>(book: Book<R>) -> Outcome<()> {
    let first = tinted(&book, user(), None).await?;
    book.change_color(edit(&first), color("blue")).await?;
    let stale = book.change_color(edit(&first), color("pink")).await;
    ensure!(
        matches!(stale, Err(CardRefusal::Write(WriteError::Stale))),
        "a stale change went through"
    )
}

struct Tinting<R>(Book<R>);

impl<R: Cards> Subject for Tinting<R> {
    type Key = CreditCardId;
    type Answer = Result<CardProfile, String>;

    async fn create(&self, owner: UserId) -> Result<CreditCardId, Cause> {
        let found = tinted(&self.0, owner, color("teal")).await?;
        Ok(found.key().card_id())
    }

    fn missing(&self) -> CreditCardId {
        UuidV7Ids.generate()
    }

    async fn read(&self, actor: UserId, record: CreditCardId) -> Result<Self::Answer, Cause> {
        let found = self.0.get(CardKey::new(actor, record)).await;
        Ok(found.map_err(|refusal| refusal.to_string()))
    }

    async fn change(&self, actor: UserId, record: CreditCardId) -> Result<Self::Answer, Cause> {
        let found = self.0.get(CardKey::new(actor, record)).await;
        let seen = found.map_or(StreamVersion::FIRST, |found| found.version());
        let change = Edit::new(request(actor, record), seen);
        let changed = self.0.change_color(change, color("pink")).await;
        Ok(changed.map_err(|refusal| refusal.to_string()))
    }

    async fn list(&self, actor: UserId) -> Result<Vec<CreditCardId>, Cause> {
        let page = self.0.list(actor, PageQuery::default()).await?;
        let ids = page.items().iter();
        Ok(ids.map(|found| found.key().card_id()).collect())
    }
}

async fn a_person_cannot_read_or_change_anothers_color<R: Cards>(book: Book<R>) -> Outcome<()> {
    Ok(check(&Tinting(book), user(), user()).await?)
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
    a_color_is_kept_from_the_registration
    a_color_is_changed_and_cleared
    the_same_color_records_nothing
    an_edit_keeps_the_color
    an_archived_card_can_change_its_color
    a_stale_change_of_color_is_refused
    a_person_cannot_read_or_change_anothers_color
);

async fn kept_across_a_rebuild(store: muninn_shared::store::Store) -> Outcome<()> {
    let cards = book(SqliteCards::new(store.clone()));
    let ana = user();
    let first = tinted(&cards, ana, color("teal")).await?;
    cards.change_color(edit(&first), color("pink")).await?;
    tinted(&cards, ana, None).await?;
    let before = cards.list(ana, PageQuery::default()).await?;
    store.rebuild(&Selection::All).await?;
    let after = cards.list(ana, PageQuery::default()).await?;
    ensure!(after == before, "the rebuild changed the colors")
}

#[test]
fn a_rebuild_keeps_the_colors_of_cards() {
    let store = store().unwrap();
    run(kept_across_a_rebuild(store)).unwrap().unwrap();
}
