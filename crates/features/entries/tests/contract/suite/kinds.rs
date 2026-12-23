//! What both repositories must do with places and sources, which share their code with tags.

use muninn_core::event_store::{Cause, StreamVersion};
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::testing::isolation::{Subject, check};
use muninn_entries::adapters::memory::MemoryItems;
use muninn_entries::adapters::sqlite::{
    MIGRATIONS, PlacesReadModel, SourcesReadModel, SqliteItems, SqliteKind,
};
use muninn_entries::application::{
    Filter, ItemBook, ItemEdit, ItemRefusal, ItemRepository, ItemRequest, PageQuery, PageSize,
    WriteError,
};
use muninn_entries::domain::{
    ItemError, ItemKey, ItemKind, ItemProfile, ItemState, Name, PlaceKind, SourceKind,
};
use muninn_shared::clock::ManualClock;
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::read_models::{ReadModels, Selection};
use muninn_shared::store::{Sources, Store, StoreSettings};

use super::support::{Outcome, ensure, run, user};

type Profile<R> = ItemProfile<<R as ItemRepository>::Kind>;
type Answered<R> = Result<Profile<R>, ItemRefusal>;

pub(super) fn book<R: ItemRepository>(items: R) -> ItemBook<R> {
    let now = muninn_core::calendar::Instant::from_unix_millis(1_000);
    ItemBook::new(items, std::sync::Arc::new(ManualClock::new(now)))
}

pub(super) async fn store() -> Outcome<Store> {
    let name = UuidV7Ids.next_uuid().to_string();
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    tokio::fs::create_dir_all(&root).await?;
    let models = ReadModels::default().with(PlacesReadModel)?;
    let settings = StoreSettings::new(root.join("muninn.db"), root.join("master.key"))
        .with_migrations(MIGRATIONS)
        .with_read_models(models.with(SourcesReadModel)?);
    let opened = Store::open(settings, Sources::default()).await?;
    let store = opened.store().clone();
    store.behind_read_models().await?;
    Ok(store)
}

fn request<K: ItemKind>(owner: UserId, item_id: K::ItemId) -> ItemRequest<K> {
    ItemRequest::new(ItemKey::new(owner, item_id), UuidV7Ids.generate())
}

pub(super) fn edit<K: ItemKind>(item: &ItemProfile<K>) -> ItemEdit<K> {
    let key = item.key();
    ItemEdit::new(request(key.owner(), key.item_id()), item.version())
}

pub(super) async fn create<R: ItemRepository>(
    book: &ItemBook<R>,
    owner: UserId,
    text: &str,
) -> Answered<R> {
    let item_id = <R::Kind as ItemKind>::ItemId::from(UuidV7Ids.next_uuid());
    let name = Name::parse(text).map_err(|_| ItemRefusal::Unknown)?;
    book.create(request(owner, item_id), name).await
}

fn taken<T>(result: &Result<T, ItemRefusal>) -> Outcome<()> {
    let held = matches!(result, Err(ItemRefusal::Write(WriteError::NameTaken)));
    ensure!(held, "the name was not refused as taken")
}

async fn a_name_is_taken_once_per_person<R: ItemRepository>(book: ItemBook<R>) -> Outcome<()> {
    let ana = user();
    let padaria = create(&book, ana, "Padaria São João").await?;
    taken(&create(&book, ana, " padaria sao joao ").await)?;
    create(&book, user(), "Padaria São João").await?;
    book.archive(edit(&padaria)).await?;
    taken(&create(&book, ana, "PADARIA SÃO JOÃO").await)
}

async fn a_no_op_records_nothing_or_is_refused<R: ItemRepository>(
    book: ItemBook<R>,
) -> Outcome<()> {
    let first = create(&book, user(), "Feira").await?;
    let same = book.rename(edit(&first), Name::parse(" Feira ")?).await?;
    ensure!(same == first, "an identical rename changed it")?;
    let refused = book.unarchive(edit(&first)).await;
    let not_archived = ItemError::NotArchived;
    ensure!(
        matches!(refused, Err(ItemRefusal::State(error)) if error == not_archived),
        "unarchived an active item"
    )
}

async fn a_life_is_recorded_and_stale_changes_are_refused<R: ItemRepository>(
    book: ItemBook<R>,
) -> Outcome<()> {
    let first = create(&book, user(), "Feira").await?;
    let renamed = book.rename(edit(&first), Name::parse("Mercado")?).await?;
    let archived = book.archive(edit(&renamed)).await?;
    ensure!(archived.state() == ItemState::Archived, "not archived")?;
    let stale = book.unarchive(edit(&first)).await;
    ensure!(
        matches!(stale, Err(ItemRefusal::Write(WriteError::Stale))),
        "a stale change went through"
    )?;
    let back = book.unarchive(edit(&archived)).await?;
    ensure!(book.get(first.key()).await? == back, "not stored")
}

async fn a_list_is_newest_first_filtered_and_paged<R: ItemRepository>(
    book: ItemBook<R>,
) -> Outcome<()> {
    let ana = user();
    create(&book, ana, "Um").await?;
    let two = create(&book, ana, "Dois").await?;
    book.archive(edit(&two)).await?;
    create(&book, ana, "Três").await?;
    let active = Filter::Only(ItemState::Active);
    let query = PageQuery::new(active, PageSize::new(1).ok_or("size")?);
    let first = book.list(ana, query.clone()).await?;
    let rest = book.list(ana, query.after(first.next())).await?;
    let names: Vec<_> = first.items().iter().chain(rest.items()).collect();
    let names: Vec<_> = names.iter().map(|item| item.name().as_str()).collect();
    ensure!(names == ["Três", "Um"] && rest.next().is_none(), "pages")
}

struct Book<R>(ItemBook<R>);

impl<R: ItemRepository> Subject for Book<R> {
    type Key = <R::Kind as ItemKind>::ItemId;
    type Answer = Result<Profile<R>, String>;

    async fn create(&self, owner: UserId) -> Result<Self::Key, Cause> {
        let item = create(&self.0, owner, "Casa").await?;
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
        let name = Name::parse(&UuidV7Ids.next_uuid().to_string())?;
        let renamed = self.0.rename(change, name).await;
        Ok(renamed.map_err(|refusal| refusal.to_string()))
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

async fn each_person_keeps_to_themselves<R: ItemRepository>(book: ItemBook<R>) -> Outcome<()> {
    Ok(check(&Book(book), user(), user()).await?)
}

async fn a_rebuild_gives_the_same<K: SqliteKind>() -> Outcome<()> {
    let store = store().await?;
    let items = book(SqliteItems::<K>::new(store.clone()));
    let ana = user();
    let casa = create(&items, ana, "Casa").await?;
    items.archive(edit(&casa)).await?;
    create(&items, ana, "Lazer").await?;
    let before = items.list(ana, PageQuery::default()).await?;
    store.rebuild(&Selection::All).await?;
    let after = items.list(ana, PageQuery::default()).await?;
    ensure!(after == before, "the rebuild changed the list")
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
                fn a_rebuild_gives_the_same() {
                    run(super::super::a_rebuild_gives_the_same::<$kind>()).unwrap().unwrap();
                }
            }
        }
    };
}

contract!(
    places,
    PlaceKind,
    a_name_is_taken_once_per_person
    a_no_op_records_nothing_or_is_refused
    a_life_is_recorded_and_stale_changes_are_refused
    a_list_is_newest_first_filtered_and_paged
    each_person_keeps_to_themselves
);
contract!(
    sources,
    SourceKind,
    a_name_is_taken_once_per_person
    a_no_op_records_nothing_or_is_refused
    a_life_is_recorded_and_stale_changes_are_refused
    a_list_is_newest_first_filtered_and_paged
    each_person_keeps_to_themselves
);
