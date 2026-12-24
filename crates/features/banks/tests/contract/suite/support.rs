//! Both repositories and use cases over them.

use std::error::Error;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use muninn_banks::adapters::memory::MemoryBanks;
use muninn_banks::adapters::sqlite::{BanksReadModel, MIGRATIONS, SqliteBanks};
use muninn_banks::application::{
    Asking, BankBook, BankRefusal, Banks, Edit, PageQuery, PageSize, Request,
};
use muninn_banks::domain::{BankId, BankLabel, BankName, BankProfile};
use muninn_core::calendar::Instant;
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_shared::clock::ManualClock;
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::read_models::ReadModels;
use muninn_shared::store::{Sources, Store, StoreSettings};

pub(super) type Outcome<T> = Result<T, Box<dyn Error + Send + Sync>>;

pub(super) type Book<R> = BankBook<R>;

/// What the clock of every book says.
pub(super) const NOW: Instant = Instant::from_unix_millis(1_000);

pub(super) fn run<T>(future: impl Future<Output = T>) -> Outcome<T> {
    Ok(tokio::runtime::Runtime::new()?.block_on(future))
}

pub(super) fn book<R: Banks>(banks: R) -> Book<R> {
    let clock = ManualClock::new(NOW);
    BankBook::new(banks, Arc::new(clock))
}

pub(super) fn memory() -> Book<MemoryBanks> {
    book(MemoryBanks::default())
}

pub(super) fn store() -> Outcome<Store> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(UuidV7Ids.next_uuid().to_string());
    run(opened(root))?
}

async fn opened(root: PathBuf) -> Outcome<Store> {
    tokio::fs::create_dir_all(&root).await?;
    let settings = StoreSettings::new(root.join("muninn.db"), root.join("master.key"))
        .with_migrations(MIGRATIONS)
        .with_read_models(ReadModels::default().with(BanksReadModel)?);
    let store = Store::open(settings, Sources::default())
        .await?
        .store()
        .clone();
    store.behind_read_models().await?;
    Ok(store)
}

pub(super) fn sqlite() -> Outcome<Book<SqliteBanks>> {
    Ok(book(SqliteBanks::new(store()?)))
}

pub(super) fn user() -> UserId {
    UuidV7Ids.generate()
}

pub(super) fn asking(owner: UserId) -> Asking {
    Asking::new(owner, UuidV7Ids.generate())
}

pub(super) fn request(owner: UserId, bank_id: BankId) -> Request {
    Request::new(asking(owner), bank_id)
}

pub(super) fn edit(found: &BankProfile) -> Edit {
    let key = found.key();
    Edit::new(request(key.owner(), key.bank_id()), found.version())
}

pub(super) fn name(text: &str) -> Outcome<BankName> {
    Ok(BankName::parse(text)?)
}

pub(super) async fn create<R: Banks>(
    book: &Book<R>,
    owner: UserId,
    text: &str,
) -> Result<BankProfile, BankRefusal> {
    let label = BankLabel::new(name(text).map_err(|_| BankRefusal::Unknown)?, None);
    let bank_id: BankId = UuidV7Ids.generate();
    book.create(request(owner, bank_id), label).await
}

/// Every bank of `owner` that `query` shows, following the pages.
pub(super) async fn all<R: Banks>(
    book: &Book<R>,
    owner: UserId,
    query: PageQuery,
) -> Result<Vec<BankProfile>, BankRefusal> {
    let mut page = book.list(asking(owner), query.clone()).await?;
    let mut found = page.items().to_vec();
    while let Some(after) = page.next() {
        let following = query.clone().after(Some(after));
        page = book.list(asking(owner), following).await?;
        found.extend_from_slice(page.items());
    }
    Ok(found)
}

pub(super) fn sized(size: u32) -> PageQuery {
    PageQuery::default().sized(PageSize::new(size).unwrap_or_default())
}

pub(super) fn names(found: &[BankProfile]) -> Vec<String> {
    let names = found.iter().map(|one| one.name().as_str().to_owned());
    names.collect()
}

pub(super) async fn known<R: Banks>(
    book: &Book<R>,
    owner: UserId,
    text: &str,
) -> Result<BankProfile, BankRefusal> {
    let found = all(book, owner, PageQuery::default()).await?;
    let found = found.into_iter().find(|one| one.name().as_str() == text);
    found.ok_or(BankRefusal::Unknown)
}
