//! Both repositories and use cases over them.

use std::error::Error;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use muninn_core::calendar::Instant;
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_entries::adapters::memory::MemoryTags;
use muninn_entries::adapters::sqlite::{MIGRATIONS, SqliteTags, TagsReadModel};
use muninn_entries::application::{Request, TagBook, TagRefusal, Tags};
use muninn_entries::domain::{Name, TagId, TagKey, TagProfile};
use muninn_shared::clock::ManualClock;
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::read_models::ReadModels;
use muninn_shared::store::{Sources, Store, StoreSettings};

pub(super) type Outcome<T> = Result<T, Box<dyn Error + Send + Sync>>;

/// Fails with the message unless the condition holds.
macro_rules! ensure {
    ($holds:expr, $what:expr) => {
        $holds
            .then_some(())
            .ok_or_else(|| Box::<dyn std::error::Error + Send + Sync>::from(String::from($what)))
    };
}

pub(super) use ensure;

pub(super) fn run<T>(future: impl Future<Output = T>) -> Outcome<T> {
    Ok(tokio::runtime::Runtime::new()?.block_on(future))
}

pub(super) fn book<R: Tags>(tags: R) -> TagBook<R> {
    let clock = ManualClock::new(Instant::from_unix_millis(1_000));
    TagBook::new(tags, Arc::new(clock))
}

pub(super) fn memory() -> TagBook<MemoryTags> {
    book(MemoryTags::default())
}

pub(super) fn store() -> Outcome<Store> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(UuidV7Ids.next_uuid().to_string());
    run(opened(root))?
}

async fn opened(root: PathBuf) -> Outcome<Store> {
    tokio::fs::create_dir_all(&root).await?;
    let settings = StoreSettings::new(root.join("muninn.db"), root.join("master.key"))
        .with_migrations(MIGRATIONS)
        .with_read_models(ReadModels::default().with(TagsReadModel)?);
    let store = Store::open(settings, Sources::default())
        .await?
        .store()
        .clone();
    store.behind_read_models().await?;
    Ok(store)
}

pub(super) fn sqlite() -> Outcome<TagBook<SqliteTags>> {
    Ok(book(SqliteTags::new(store()?)))
}

pub(super) fn user() -> UserId {
    UuidV7Ids.generate()
}

pub(super) fn request(owner: UserId, tag_id: TagId) -> Request {
    Request::new(TagKey::new(owner, tag_id), UuidV7Ids.generate())
}

/// Creates a tag of `owner` named `text`.
pub(super) async fn create<R: Tags>(
    book: &TagBook<R>,
    owner: UserId,
    text: &str,
) -> Result<TagProfile, TagRefusal> {
    let tag_id: TagId = UuidV7Ids.generate();
    let name = Name::parse(text).map_err(|_| TagRefusal::Unknown)?;
    book.create(request(owner, tag_id), name).await
}
