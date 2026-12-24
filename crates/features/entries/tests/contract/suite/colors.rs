//! What both repositories must do with the color of a tag, a place and a source.

use muninn_core::event_store::{Cause, StreamVersion};
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::testing::isolation::{Subject, check};
use muninn_entries::adapters::memory::MemoryItems;
use muninn_entries::adapters::sqlite::{SqliteItems, SqliteKind};
use muninn_entries::application::{
    ItemBook, ItemEdit, ItemRefusal, ItemRepository, PageQuery, WriteError,
};
use muninn_entries::domain::{
    Color, ItemKey, ItemKind, Label, Name, PlaceKind, SourceKind, TagKind,
};
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::read_models::Selection;

use super::icons::{Answered, Profile, book, edit, request, store};
use super::support::{Outcome, ensure, run, user};

fn color(key: &str) -> Option<Color> {
    Color::parse(key).ok()
}

async fn create<R: ItemRepository>(
    book: &ItemBook<R>,
    owner: UserId,
    tint: Option<Color>,
) -> Answered<R> {
    let item_id = <R::Kind as ItemKind>::ItemId::from(UuidV7Ids.next_uuid());
    let name = UuidV7Ids.next_uuid().simple().to_string();
    let name = Name::parse(&name).map_err(|_| ItemRefusal::Unknown)?;
    let label = Label::new(name, None).tinted(tint);
    book.create(request(owner, item_id), label).await
}

async fn a_color_is_kept_from_the_creation<R: ItemRepository>(book: ItemBook<R>) -> Outcome<()> {
    let tinted = create(&book, user(), color("teal")).await?;
    ensure!(
        tinted.color() == color("teal"),
        "the color was not answered"
    )?;
    ensure!(book.get(tinted.key()).await? == tinted, "not stored")?;
    let plain = create(&book, user(), None).await?;
    ensure!(
        book.get(plain.key()).await?.color().is_none(),
        "a color appeared"
    )
}

async fn a_color_is_changed_and_cleared<R: ItemRepository>(book: ItemBook<R>) -> Outcome<()> {
    let first = create(&book, user(), None).await?;
    let tinted = book.change_color(edit(&first), color("red")).await?;
    ensure!(tinted.color() == color("red"), "not changed")?;
    ensure!(book.get(first.key()).await? == tinted, "not stored")?;
    let cleared = book.change_color(edit(&tinted), None).await?;
    ensure!(cleared.color().is_none(), "not cleared")?;
    ensure!(
        book.get(first.key()).await? == cleared,
        "not stored cleared"
    )
}

async fn the_same_color_records_nothing<R: ItemRepository>(book: ItemBook<R>) -> Outcome<()> {
    let first = create(&book, user(), color("red")).await?;
    let same = book.change_color(edit(&first), color("red")).await?;
    ensure!(same == first, "an identical color changed it")?;
    ensure!(
        book.get(first.key()).await? == first,
        "something was recorded"
    )
}

async fn an_archived_item_can_change_its_color<R: ItemRepository>(
    book: ItemBook<R>,
) -> Outcome<()> {
    let first = create(&book, user(), None).await?;
    let archived = book.archive(edit(&first)).await?;
    let tinted = book.change_color(edit(&archived), color("blue")).await?;
    ensure!(tinted.state() == archived.state(), "the state changed")?;
    ensure!(tinted.color() == color("blue"), "not changed")
}

async fn a_stale_change_of_color_is_refused<R: ItemRepository>(book: ItemBook<R>) -> Outcome<()> {
    let first = create(&book, user(), None).await?;
    book.change_color(edit(&first), color("blue")).await?;
    let stale = book.change_color(edit(&first), color("pink")).await;
    ensure!(
        matches!(stale, Err(ItemRefusal::Write(WriteError::Stale))),
        "a stale change went through"
    )
}

struct Tinting<R>(ItemBook<R>);

impl<R: ItemRepository> Subject for Tinting<R> {
    type Key = <R::Kind as ItemKind>::ItemId;
    type Answer = Result<Profile<R>, String>;

    async fn create(&self, owner: UserId) -> Result<Self::Key, Cause> {
        let item = create(&self.0, owner, color("teal")).await?;
        Ok(item.key().item_id())
    }

    fn missing(&self) -> Self::Key {
        Self::Key::from(UuidV7Ids.next_uuid())
    }

    async fn read(&self, actor: UserId, record: Self::Key) -> Result<Self::Answer, Cause> {
        let found = self.0.get(ItemKey::new(actor, record)).await;
        Ok(found.map_err(|refusal| refusal.to_string()))
    }

    async fn change(&self, actor: UserId, record: Self::Key) -> Result<Self::Answer, Cause> {
        let found = self.0.get(ItemKey::new(actor, record)).await;
        let seen = found.map_or(StreamVersion::FIRST, |item| item.version());
        let change = ItemEdit::new(request(actor, record), seen);
        let changed = self.0.change_color(change, color("pink")).await;
        Ok(changed.map_err(|refusal| refusal.to_string()))
    }

    async fn list(&self, actor: UserId) -> Result<Vec<Self::Key>, Cause> {
        let page = self.0.list(actor, PageQuery::default()).await?;
        Ok(page
            .items()
            .iter()
            .map(|item| item.key().item_id())
            .collect())
    }
}

async fn a_person_cannot_read_or_change_anothers_color<R: ItemRepository>(
    book: ItemBook<R>,
) -> Outcome<()> {
    Ok(check(&Tinting(book), user(), user()).await?)
}

async fn a_rebuild_keeps_the_colors<K: SqliteKind>() -> Outcome<()> {
    let store = store().await?;
    let items = book(SqliteItems::<K>::new(store.clone()));
    let ana = user();
    let first = create(&items, ana, color("teal")).await?;
    items.change_color(edit(&first), color("pink")).await?;
    create(&items, ana, None).await?;
    let before = items.list(ana, PageQuery::default()).await?;
    store.rebuild(&Selection::All).await?;
    let after = items.list(ana, PageQuery::default()).await?;
    ensure!(after == before, "the rebuild changed the colors")
}

macro_rules! contract {
    ($kinds:ident, $kind:ty, $($behaviour:ident)+) => {
        mod $kinds {
            mod in_memory {
                use super::super::*;
                $(#[test]
                fn $behaviour() {
                    let items = MemoryItems::<$kind>::default();
                    run(super::super::$behaviour(book(items))).unwrap().unwrap();
                })+
            }
            mod on_sqlite {
                use super::super::*;
                $(#[test]
                fn $behaviour() {
                    run(async {
                        let items = SqliteItems::<$kind>::new(store().await?);
                        super::super::$behaviour(book(items)).await
                    })
                    .unwrap()
                    .unwrap();
                })+
                #[test]
                fn a_rebuild_keeps_the_colors() {
                    run(super::super::a_rebuild_keeps_the_colors::<$kind>()).unwrap().unwrap();
                }
            }
        }
    };
}

macro_rules! contracts {
    ($($kinds:ident $kind:ty),+) => {
        $(contract!(
            $kinds,
            $kind,
            a_color_is_kept_from_the_creation
            a_color_is_changed_and_cleared
            the_same_color_records_nothing
            an_archived_item_can_change_its_color
            a_stale_change_of_color_is_refused
            a_person_cannot_read_or_change_anothers_color
        );)+
    };
}

contracts!(tags TagKind, places PlaceKind, sources SourceKind);
