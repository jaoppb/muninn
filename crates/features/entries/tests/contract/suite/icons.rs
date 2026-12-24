//! What both repositories must do with the icon of a tag, a place and a source.

use muninn_core::event_store::{Cause, StreamVersion};
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::testing::isolation::{Subject, check};
use muninn_entries::adapters::memory::MemoryItems;
use muninn_entries::adapters::sqlite::{
    MIGRATIONS, PlacesReadModel, SourcesReadModel, SqliteItems, SqliteKind, TagsReadModel,
};
use muninn_entries::application::{
    ItemBook, ItemEdit, ItemRefusal, ItemRepository, ItemRequest, PageQuery, WriteError,
};
use muninn_entries::domain::{
    Icon, ItemKey, ItemKind, ItemProfile, Label, Name, PlaceKind, SourceKind, TagKind,
};
use muninn_shared::clock::ManualClock;
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::read_models::{ReadModels, Selection};
use muninn_shared::store::{Sources, Store, StoreSettings};

use super::support::{Outcome, ensure, run, user};

pub(super) type Profile<R> = ItemProfile<<R as ItemRepository>::Kind>;
pub(super) type Answered<R> = Result<Profile<R>, ItemRefusal>;

pub(super) fn book<R: ItemRepository>(items: R) -> ItemBook<R> {
    let now = muninn_core::calendar::Instant::from_unix_millis(1_000);
    ItemBook::new(items, std::sync::Arc::new(ManualClock::new(now)))
}

pub(super) async fn store() -> Outcome<Store> {
    let name = UuidV7Ids.next_uuid().to_string();
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    tokio::fs::create_dir_all(&root).await?;
    let models = ReadModels::default().with(TagsReadModel)?;
    let models = models.with(PlacesReadModel)?.with(SourcesReadModel)?;
    let settings = StoreSettings::new(root.join("muninn.db"), root.join("master.key"))
        .with_migrations(MIGRATIONS)
        .with_read_models(models);
    let opened = Store::open(settings, Sources::default()).await?;
    let store = opened.store().clone();
    store.behind_read_models().await?;
    Ok(store)
}

pub(super) fn request<K: ItemKind>(owner: UserId, item_id: K::ItemId) -> ItemRequest<K> {
    ItemRequest::new(ItemKey::new(owner, item_id), UuidV7Ids.generate())
}

pub(super) fn edit<K: ItemKind>(item: &ItemProfile<K>) -> ItemEdit<K> {
    let key = item.key();
    ItemEdit::new(request(key.owner(), key.item_id()), item.version())
}

fn icon(key: &str) -> Option<Icon> {
    Icon::parse(key).ok()
}

pub(super) async fn create<R: ItemRepository>(
    book: &ItemBook<R>,
    owner: UserId,
    drawn: Option<Icon>,
) -> Answered<R> {
    let item_id = <R::Kind as ItemKind>::ItemId::from(UuidV7Ids.next_uuid());
    let name = Name::parse(&item_id_name()).map_err(|_| ItemRefusal::Unknown)?;
    book.create(request(owner, item_id), Label::new(name, drawn))
        .await
}

/// A name no other item has.
fn item_id_name() -> String {
    UuidV7Ids.next_uuid().simple().to_string()
}

async fn an_icon_is_kept_from_the_creation<R: ItemRepository>(book: ItemBook<R>) -> Outcome<()> {
    let drawn = create(&book, user(), icon("star")).await?;
    ensure!(drawn.icon() == icon("star"), "the icon was not answered")?;
    ensure!(
        book.get(drawn.key()).await? == drawn,
        "the icon was not stored"
    )?;
    let plain = create(&book, user(), None).await?;
    ensure!(
        book.get(plain.key()).await?.icon().is_none(),
        "an icon appeared"
    )
}

async fn an_icon_is_changed_and_cleared<R: ItemRepository>(book: ItemBook<R>) -> Outcome<()> {
    let first = create(&book, user(), None).await?;
    let drawn = book.change_icon(edit(&first), icon("gift")).await?;
    ensure!(drawn.icon() == icon("gift"), "not changed")?;
    ensure!(book.get(first.key()).await? == drawn, "not stored")?;
    let cleared = book.change_icon(edit(&drawn), None).await?;
    ensure!(cleared.icon().is_none(), "not cleared")?;
    ensure!(
        book.get(first.key()).await? == cleared,
        "not stored cleared"
    )
}

async fn the_same_icon_records_nothing<R: ItemRepository>(book: ItemBook<R>) -> Outcome<()> {
    let first = create(&book, user(), icon("gift")).await?;
    let same = book.change_icon(edit(&first), icon("gift")).await?;
    ensure!(same == first, "an identical icon changed it")?;
    ensure!(
        book.get(first.key()).await? == first,
        "something was recorded"
    )
}

async fn an_archived_item_can_change_its_icon<R: ItemRepository>(book: ItemBook<R>) -> Outcome<()> {
    let first = create(&book, user(), None).await?;
    let archived = book.archive(edit(&first)).await?;
    let drawn = book.change_icon(edit(&archived), icon("pet")).await?;
    ensure!(drawn.state() == archived.state(), "the state changed")?;
    ensure!(drawn.icon() == icon("pet"), "not changed")
}

async fn a_stale_change_of_icon_is_refused<R: ItemRepository>(book: ItemBook<R>) -> Outcome<()> {
    let first = create(&book, user(), None).await?;
    book.change_icon(edit(&first), icon("pet")).await?;
    let stale = book.change_icon(edit(&first), icon("gas")).await;
    ensure!(
        matches!(stale, Err(ItemRefusal::Write(WriteError::Stale))),
        "a stale change went through"
    )
}

struct Drawing<R>(ItemBook<R>);

impl<R: ItemRepository> Subject for Drawing<R> {
    type Key = <R::Kind as ItemKind>::ItemId;
    type Answer = Result<Profile<R>, String>;

    async fn create(&self, owner: UserId) -> Result<Self::Key, Cause> {
        let item = create(&self.0, owner, icon("star")).await?;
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
        let changed = self.0.change_icon(change, icon("gas")).await;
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

async fn a_person_cannot_read_or_change_anothers_icon<R: ItemRepository>(
    book: ItemBook<R>,
) -> Outcome<()> {
    Ok(check(&Drawing(book), user(), user()).await?)
}

async fn a_rebuild_keeps_the_icons<K: SqliteKind>() -> Outcome<()> {
    let store = store().await?;
    let items = book(SqliteItems::<K>::new(store.clone()));
    let ana = user();
    let first = create(&items, ana, icon("star")).await?;
    items.change_icon(edit(&first), icon("gas")).await?;
    create(&items, ana, None).await?;
    let before = items.list(ana, PageQuery::default()).await?;
    store.rebuild(&Selection::All).await?;
    let after = items.list(ana, PageQuery::default()).await?;
    ensure!(after == before, "the rebuild changed the icons")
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
                fn a_rebuild_keeps_the_icons() {
                    run(super::super::a_rebuild_keeps_the_icons::<$kind>()).unwrap().unwrap();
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
            an_icon_is_kept_from_the_creation
            an_icon_is_changed_and_cleared
            the_same_icon_records_nothing
            an_archived_item_can_change_its_icon
            a_stale_change_of_icon_is_refused
            a_person_cannot_read_or_change_anothers_icon
        );)+
    };
}

contracts!(tags TagKind, places PlaceKind, sources SourceKind);
