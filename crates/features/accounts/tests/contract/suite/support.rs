//! Both repositories, a fake of the movements and use cases over them.

use std::error::Error;
use std::future::{Future, ready};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use muninn_accounts::adapters::memory::MemoryAccounts;
use muninn_accounts::adapters::sqlite::{
    AccountsReadModel, MIGRATIONS, SqliteAccounts, TransfersReadModel,
};
use muninn_accounts::application::{
    AccountBalance, AccountBook, AccountRefusal, Accounts, Edit, MovementWindow, Movements,
    PortError, Request,
};
use muninn_accounts::domain::{
    AccountDetails, AccountKey, AccountName, BankAccountId, Institution, Opening,
};
use muninn_core::calendar::{CalendarDate, Instant};
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::money::{Currency, Money};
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

/// One movement of one account on one day.
#[derive(Debug, Clone, Copy)]
pub(super) struct Movement {
    pub(super) account: BankAccountId,
    pub(super) date: CalendarDate,
    pub(super) minor_units: i64,
}

/// Movements as another slice would record them. Clones share them.
#[derive(Debug, Clone, Default)]
pub(super) struct Ledger(Arc<Mutex<Vec<Movement>>>);

impl Ledger {
    pub(super) fn record(&self, movement: Movement) {
        let mut movements = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        movements.push(movement);
    }

    fn sum(&self, window: MovementWindow) -> Money {
        let movements = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let counted = movements
            .iter()
            .filter(|movement| movement.account == window.key().account_id())
            .filter(|movement| movement.date >= window.from())
            .map(|movement| movement.minor_units);
        let total = counted.sum();
        drop(movements);
        Money::new(total, window.currency())
    }
}

impl Movements for Ledger {
    fn net(&self, window: MovementWindow) -> impl Future<Output = Result<Money, PortError>> + Send {
        ready(Ok(self.sum(window)))
    }
}

pub(super) type Book<R> = AccountBook<R, Ledger>;

pub(super) fn run<T>(future: impl Future<Output = T>) -> Outcome<T> {
    Ok(tokio::runtime::Runtime::new()?.block_on(future))
}

pub(super) fn book<R: Accounts>(accounts: R, ledger: Ledger) -> Book<R> {
    let clock = ManualClock::new(Instant::from_unix_millis(1_000));
    AccountBook::new(accounts, ledger, Arc::new(clock))
}

pub(super) fn memory() -> Book<MemoryAccounts> {
    book(MemoryAccounts::default(), Ledger::default())
}

pub(super) fn store() -> Outcome<Store> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(UuidV7Ids.next_uuid().to_string());
    run(opened(root))?
}

async fn opened(root: PathBuf) -> Outcome<Store> {
    tokio::fs::create_dir_all(&root).await?;
    let settings = StoreSettings::new(root.join("muninn.db"), root.join("master.key"))
        .with_migrations(MIGRATIONS)
        .with_read_models(
            ReadModels::default()
                .with(AccountsReadModel)?
                .with(TransfersReadModel)?,
        );
    let store = Store::open(settings, Sources::default())
        .await?
        .store()
        .clone();
    store.behind_read_models().await?;
    Ok(store)
}

pub(super) fn sqlite() -> Outcome<Book<SqliteAccounts>> {
    Ok(book(SqliteAccounts::new(store()?), Ledger::default()))
}

pub(super) fn user() -> UserId {
    UuidV7Ids.generate()
}

pub(super) fn request(owner: UserId, account_id: BankAccountId) -> Request {
    let key = AccountKey::new(owner, account_id);
    Request::new(key, UuidV7Ids.generate())
}

pub(super) fn edit(found: &AccountBalance) -> Edit {
    let key = found.profile().key();
    let request = request(key.owner(), key.account_id());
    Edit::new(request, found.profile().version())
}

pub(super) fn day(text: &str) -> Outcome<CalendarDate> {
    Ok(text.parse()?)
}

pub(super) fn name(text: &str) -> Outcome<AccountName> {
    Ok(AccountName::parse(text)?)
}

pub(super) fn opening(minor_units: i64, date: &str) -> Outcome<Opening> {
    let balance = Money::new(minor_units, Currency::BRL);
    Ok(Opening::new(balance, day(date)?))
}

pub(super) fn details(text: &str) -> Outcome<AccountDetails> {
    let institution = Institution::parse("Inter")?;
    Ok(AccountDetails::new(
        name(text)?,
        institution,
        opening(1_000, "2026-03-01")?,
    ))
}

/// Opens an account of `owner` named `text`, with 10.00 on 2026-03-01.
pub(super) async fn open<R: Accounts>(
    book: &Book<R>,
    owner: UserId,
    text: &str,
) -> Result<AccountBalance, AccountRefusal> {
    let account_id: BankAccountId = UuidV7Ids.generate();
    let details = details(text).map_err(|_| AccountRefusal::Unknown)?;
    book.open(request(owner, account_id), details).await
}
