//! Both repositories and use cases over them.

use std::error::Error;
use std::future::Future;
use std::future::ready;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use muninn_cards::adapters::memory::MemoryCards;
use muninn_cards::adapters::sqlite::{CardsReadModel, MIGRATIONS, PaymentsReadModel, SqliteCards};
use muninn_cards::application::{
    CardBook, CardRefusal, Cards, Edit, PortError, Request, Spending, SpendingQuery,
};
use muninn_cards::domain::{
    CardDetails, CardKey, CardLabels, CardName, CardProfile, CreditCardId, CreditLimit, Cycle,
    DayOfMonth, Issuer, Purchase, PurchaseDetail,
};
use muninn_core::calendar::{CalendarDate, Instant};
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::money::{Currency, InstallmentCount, InstallmentPlan, Money};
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

pub(super) type Book<R> = CardBook<R, Spent>;

/// An amount in a number of installments.
#[derive(Debug, Clone, Copy)]
pub(super) struct Split {
    pub(super) minor_units: i64,
    pub(super) count: u16,
}

/// What the test says was spent on every card.
#[derive(Debug, Clone, Default)]
pub(super) struct Spent(Arc<AtomicI64>, Arc<Mutex<Vec<Purchase>>>);

impl Spent {
    pub(super) fn set(&self, minor_units: i64) {
        self.0.store(minor_units, Ordering::SeqCst);
    }

    /// Records a purchase of `minor_units` BRL on `date`, on whatever card is asked about.
    pub(super) fn bought(&self, date: CalendarDate, minor_units: i64) {
        let count = 1;
        self.bought_in(date, Split { minor_units, count });
    }

    /// The same billed in installments.
    pub(super) fn bought_in(&self, date: CalendarDate, split: Split) {
        let minor_units = split.minor_units;
        let count = InstallmentCount::new(split.count).unwrap_or(InstallmentCount::ONE);
        let detail = PurchaseDetail::new(UuidV7Ids.generate(), None, Vec::new());
        let amount = Money::new(minor_units, Currency::BRL);
        let drafted = Purchase::drafted(UuidV7Ids.generate(), date, amount);
        let found = drafted
            .in_installments(InstallmentPlan::over(count))
            .with(detail);
        self.0.fetch_add(minor_units, Ordering::SeqCst);
        let mut held = self.1.lock().unwrap_or_else(PoisonError::into_inner);
        held.insert(0, found);
    }
}

impl Spending for Spent {
    fn spent(&self, query: SpendingQuery) -> impl Future<Output = Result<Money, PortError>> + Send {
        let spent = self.0.load(Ordering::SeqCst);
        ready(Ok(Money::new(spent, query.currency())))
    }

    fn purchases(
        &self,
        _query: SpendingQuery,
    ) -> impl Future<Output = Result<Vec<Purchase>, PortError>> + Send {
        let held = self.1.lock().unwrap_or_else(PoisonError::into_inner);
        ready(Ok(held.clone()))
    }
}

pub(super) fn run<T>(future: impl Future<Output = T>) -> Outcome<T> {
    Ok(tokio::runtime::Runtime::new()?.block_on(future))
}

pub(super) fn book<R: Cards>(cards: R) -> Book<R> {
    timed(cards).book
}

/// A book with the clock and the spending a test moves.
pub(super) struct Timed<R> {
    pub(super) book: Book<R>,
    pub(super) clock: ManualClock,
    pub(super) spent: Spent,
}

pub(super) fn timed<R: Cards>(cards: R) -> Timed<R> {
    let clock = ManualClock::new(Instant::from_unix_millis(1_000));
    let spent = Spent::default();
    let book = CardBook::new(cards, spent.clone(), Arc::new(clock.clone()));
    Timed { book, clock, spent }
}

pub(super) fn memory() -> Book<MemoryCards> {
    book(MemoryCards::default())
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
                .with(CardsReadModel)?
                .with(PaymentsReadModel)?,
        );
    let store = Store::open(settings, Sources::default())
        .await?
        .store()
        .clone();
    store.behind_read_models().await?;
    Ok(store)
}

pub(super) fn sqlite() -> Outcome<Book<SqliteCards>> {
    Ok(book(SqliteCards::new(store()?)))
}

pub(super) fn user() -> UserId {
    UuidV7Ids.generate()
}

pub(super) fn request(owner: UserId, card_id: CreditCardId) -> Request {
    Request::new(CardKey::new(owner, card_id), UuidV7Ids.generate())
}

pub(super) fn edit(found: &CardProfile) -> Edit {
    let key = found.key();
    let request = request(key.owner(), key.card_id());
    Edit::new(request, found.version())
}

pub(super) fn details(text: &str) -> Outcome<CardDetails> {
    let cycle = Cycle::new(DayOfMonth::new(3)?, DayOfMonth::new(10)?);
    let limit = CreditLimit::new(Money::new(500_000, Currency::BRL))?;
    let issuer = Issuer::parse("Inter")?;
    let labels = CardLabels::new(CardName::parse(text)?, issuer);
    Ok(CardDetails::new(labels, limit, cycle))
}

/// Registers a card of `owner` named `text`.
pub(super) async fn register<R: Cards>(
    book: &Book<R>,
    owner: UserId,
    text: &str,
) -> Result<CardProfile, CardRefusal> {
    let card_id: CreditCardId = UuidV7Ids.generate();
    let details = details(text).map_err(|_| CardRefusal::Unknown)?;
    book.register(request(owner, card_id), details.into()).await
}
