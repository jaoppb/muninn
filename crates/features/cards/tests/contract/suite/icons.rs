//! What both repositories must do with the icon of a card.

use muninn_cards::application::{CardRefusal, Cards, Edit, PageQuery, WriteError};
use muninn_cards::domain::{CardKey, CardProfile, CreditCardId, Icon, Registration};
use muninn_core::event_store::{Cause, StreamVersion};
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::testing::isolation::{Subject, check};
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::read_models::Selection;

use muninn_cards::adapters::sqlite::SqliteCards;

use super::support::{
    Book, Outcome, book, details, edit, ensure, memory, request, run, sqlite, store, user,
};

fn icon(key: &str) -> Option<Icon> {
    Icon::parse(key).ok()
}

async fn drawn<R: Cards>(
    book: &Book<R>,
    owner: UserId,
    icon: Option<Icon>,
) -> Outcome<CardProfile> {
    let card_id: CreditCardId = UuidV7Ids.generate();
    let registration = Registration::from(details("Roxinho")?).drawn(icon);
    Ok(book.register(request(owner, card_id), registration).await?)
}

fn icon_of(found: &CardProfile) -> Option<Icon> {
    found.card().icon()
}

async fn an_icon_is_kept_from_the_registration<R: Cards>(book: Book<R>) -> Outcome<()> {
    let starred = drawn(&book, user(), icon("star")).await?;
    ensure!(icon_of(&starred) == icon("star"), "not answered")?;
    ensure!(book.get(starred.key()).await? == starred, "not stored")?;
    let plain = drawn(&book, user(), None).await?;
    ensure!(
        icon_of(&book.get(plain.key()).await?).is_none(),
        "an icon appeared"
    )
}

async fn an_icon_is_changed_and_cleared<R: Cards>(book: Book<R>) -> Outcome<()> {
    let first = drawn(&book, user(), None).await?;
    let gifted = book.change_icon(edit(&first), icon("gift")).await?;
    ensure!(icon_of(&gifted) == icon("gift"), "not changed")?;
    ensure!(book.get(first.key()).await? == gifted, "not stored")?;
    let cleared = book.change_icon(edit(&gifted), None).await?;
    ensure!(icon_of(&cleared).is_none(), "not cleared")?;
    ensure!(
        book.get(first.key()).await? == cleared,
        "not stored cleared"
    )
}

async fn the_same_icon_records_nothing<R: Cards>(book: Book<R>) -> Outcome<()> {
    let first = drawn(&book, user(), icon("gift")).await?;
    let same = book.change_icon(edit(&first), icon("gift")).await?;
    ensure!(same == first, "an identical icon changed it")?;
    ensure!(book.get(first.key()).await? == first, "an event")
}

async fn an_edit_keeps_the_icon<R: Cards>(book: Book<R>) -> Outcome<()> {
    let first = drawn(&book, user(), icon("gift")).await?;
    let edited = book.edit(edit(&first), details("Black")?).await?;
    ensure!(icon_of(&edited) == icon("gift"), "lost")?;
    ensure!(book.get(first.key()).await? == edited, "not stored")
}

async fn an_archived_card_can_change_its_icon<R: Cards>(book: Book<R>) -> Outcome<()> {
    let first = drawn(&book, user(), None).await?;
    let archived = book.archive(edit(&first)).await?;
    let changed = book.change_icon(edit(&archived), icon("pet")).await?;
    ensure!(icon_of(&changed) == icon("pet"), "not changed")?;
    ensure!(book.get(first.key()).await? == changed, "not stored")
}

async fn a_stale_change_of_icon_is_refused<R: Cards>(book: Book<R>) -> Outcome<()> {
    let first = drawn(&book, user(), None).await?;
    book.change_icon(edit(&first), icon("pet")).await?;
    let stale = book.change_icon(edit(&first), icon("gas")).await;
    ensure!(
        matches!(stale, Err(CardRefusal::Write(WriteError::Stale))),
        "a stale change went through"
    )
}

struct Drawing<R>(Book<R>);

impl<R: Cards> Subject for Drawing<R> {
    type Key = CreditCardId;
    type Answer = Result<CardProfile, String>;

    async fn create(&self, owner: UserId) -> Result<CreditCardId, Cause> {
        let found = drawn(&self.0, owner, icon("star")).await?;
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
        let changed = self.0.change_icon(change, icon("gas")).await;
        Ok(changed.map_err(|refusal| refusal.to_string()))
    }

    async fn list(&self, actor: UserId) -> Result<Vec<CreditCardId>, Cause> {
        let page = self.0.list(actor, PageQuery::default()).await?;
        let ids = page.items().iter();
        Ok(ids.map(|found| found.key().card_id()).collect())
    }
}

async fn a_person_cannot_read_or_change_anothers_icon<R: Cards>(book: Book<R>) -> Outcome<()> {
    Ok(check(&Drawing(book), user(), user()).await?)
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
    an_icon_is_kept_from_the_registration
    an_icon_is_changed_and_cleared
    the_same_icon_records_nothing
    an_edit_keeps_the_icon
    an_archived_card_can_change_its_icon
    a_stale_change_of_icon_is_refused
    a_person_cannot_read_or_change_anothers_icon
);

async fn kept_across_a_rebuild(store: muninn_shared::store::Store) -> Outcome<()> {
    let cards = book(SqliteCards::new(store.clone()));
    let ana = user();
    let first = drawn(&cards, ana, icon("star")).await?;
    cards.change_icon(edit(&first), icon("gas")).await?;
    drawn(&cards, ana, None).await?;
    let before = cards.list(ana, PageQuery::default()).await?;
    store.rebuild(&Selection::All).await?;
    let after = cards.list(ana, PageQuery::default()).await?;
    ensure!(after == before, "the rebuild changed the icons")
}

#[test]
fn a_rebuild_keeps_the_icons_of_cards() {
    let store = store().unwrap();
    run(kept_across_a_rebuild(store)).unwrap().unwrap();
}
