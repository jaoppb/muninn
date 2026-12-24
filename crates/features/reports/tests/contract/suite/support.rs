//! A history as the other slices record it, told to the fake and to SQLite.

use std::error::Error;
use std::future::Future;
use std::path::Path;
use std::pin::Pin;
use std::sync::Arc;

use super::entries::{Act, Spec, event};
use muninn_accounts::events::{
    AccountBank, AccountCodec, AccountDetails, AccountEvent, AccountName, BankAccount,
    BankAccountId, Institution, Opening, Transfer, TransferCodec, TransferEvent, TransferId,
};
use muninn_core::Uuid;
use muninn_core::calendar::Instant;
use muninn_core::event_store::{
    Aggregate, EventContext, EventStream as _, ExpectedVersion, LoadError, NonEmpty, StreamRef,
    StreamWrite,
};
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::money::Money;
use muninn_entries::events::{
    Entry, EntryId, ExpenseCodec, ExpenseKind, IncomeCodec, IncomeKind, Item, ItemEvent, Name,
    TagCodec, TagId, TagKind,
};
use muninn_reports::adapters::memory::{MemoryMonths, Stream};
use muninn_reports::adapters::sqlite::{MIGRATIONS, MonthsReadModel, SqliteMonths};
use muninn_reports::application::{MonthQuery, MonthViews, Reports};
use muninn_reports::domain::MonthReport;
use muninn_shared::clock::ManualClock;
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::events::EventCodec;
use muninn_shared::store::read_models::ReadModels;
use muninn_shared::store::{Sources, Store, StoreSettings};

pub(super) type Outcome<T> = Result<T, Box<dyn Error + Send + Sync>>;

pub(super) fn run<T>(future: impl Future<Output = T>) -> Outcome<T> {
    Ok(tokio::runtime::Runtime::new()?.block_on(future))
}

/// When the events of a world are told.
pub(super) const TOLD: Instant = Instant::from_unix_millis(1);

pub(super) fn new_id() -> Uuid {
    UuidV7Ids.next_uuid()
}

pub(super) fn user() -> UserId {
    UuidV7Ids.generate()
}

#[derive(Debug, Clone)]
pub(super) enum World {
    Memory(MemoryMonths),
    Sqlite(Store),
}

pub(super) fn memory() -> World {
    World::Memory(MemoryMonths::default())
}

pub(super) async fn sqlite() -> Outcome<World> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(new_id().to_string());
    tokio::fs::create_dir_all(&root).await?;
    let settings = StoreSettings::new(root.join("muninn.db"), root.join("master.key"))
        .with_migrations(MIGRATIONS)
        .with_read_models(ReadModels::default().with(MonthsReadModel)?);
    let store = Store::open(settings, Sources::default())
        .await?
        .store()
        .clone();
    store.behind_read_models().await?;
    Ok(World::Sqlite(store))
}

/// Appends `event` to the stream of `owner`, creating it when there is none.
pub(super) async fn append<A: Aggregate>(
    store: &Store,
    codec: impl EventCodec<A::Event> + 'static,
    (owner, identity, event): (UserId, A::Identity, A::Event),
) -> Outcome<()>
where
    A::Identity: Copy,
{
    let stream = store.events::<A, _>(codec);
    let target = |identity| StreamRef::new(owner, identity);
    let expected = match stream.load(target(identity)).await {
        Ok(loaded) => ExpectedVersion::Exact(loaded.version()),
        Err(LoadError::NotFound) => ExpectedVersion::NoStream,
        Err(error) => return Err(error.into()),
    };
    let context = EventContext::new(owner, TOLD, UuidV7Ids.generate());
    let write = StreamWrite::new(expected, NonEmpty::new(event), context);
    stream.append(target(identity), write).await?;
    Ok(())
}

pub(super) fn money(minor_units: i64, currency: &str) -> Outcome<Money> {
    Ok(Money::new(minor_units, currency.parse()?))
}

pub(super) fn opening(minor_units: i64, currency: &str, date: &str) -> Outcome<Opening> {
    Ok(Opening::new(money(minor_units, currency)?, date.parse()?))
}

/// One person writing into a world.
#[derive(Debug, Clone)]
pub(super) struct Person {
    pub(super) world: World,
    pub(super) owner: UserId,
}

type Told<A> = (UserId, <A as Aggregate>::Identity, <A as Aggregate>::Event);

async fn to_account(store: &Store, told: Told<BankAccount>) -> Outcome<()> {
    append::<BankAccount>(store, AccountCodec, told).await
}

async fn to_transfer(store: &Store, told: Told<Transfer>) -> Outcome<()> {
    append::<Transfer>(store, TransferCodec, told).await
}

async fn to_tag(store: &Store, told: Told<Item<TagKind>>) -> Outcome<()> {
    append::<Item<TagKind>>(store, TagCodec, told).await
}

async fn to_expense(store: &Store, told: Told<Entry<ExpenseKind>>) -> Outcome<()> {
    append::<Entry<ExpenseKind>>(store, ExpenseCodec, told).await
}

async fn to_income(store: &Store, told: Told<Entry<IncomeKind>>) -> Outcome<()> {
    append::<Entry<IncomeKind>>(store, IncomeCodec, told).await
}

async fn summed<V: MonthViews>(views: V, query: MonthQuery) -> Outcome<MonthReport> {
    // 2026-06-15, the day the month is asked.
    let clock = ManualClock::new(Instant::from_unix_millis(1_781_481_600_000));
    Ok(Reports::new(views, Arc::new(clock)).month(query).await?)
}
impl Person {
    pub(super) async fn account(&self, account: Uuid, event: AccountEvent) -> Outcome<()> {
        let key = BankAccountId::from(account);
        let stream = Stream::new(self.owner, account.into()).dated(TOLD);
        match &self.world {
            World::Memory(months) => months.account(stream, &event),
            World::Sqlite(store) => to_account(store, (self.owner, key, event)).await?,
        }
        Ok(())
    }

    /// Opens an account with this balance, currency and date.
    pub(super) async fn open(&self, name: &str, held: Opening) -> Outcome<Uuid> {
        let account = new_id();
        let institution = AccountBank::Institution(Institution::parse("Inter")?);
        let details = AccountDetails::new(AccountName::parse(name)?, institution, held);
        self.account(account, AccountEvent::Opened(details)).await?;
        Ok(account)
    }

    pub(super) async fn transfer(&self, transfer: Uuid, event: TransferEvent) -> Outcome<()> {
        let key = TransferId::from(transfer);
        let stream = Stream::new(self.owner, key).dated(TOLD);
        match &self.world {
            World::Memory(months) => months.transfer(stream, &event),
            World::Sqlite(store) => to_transfer(store, (self.owner, key, event)).await?,
        }
        Ok(())
    }

    pub(super) async fn tag(&self, tag: Uuid, event: ItemEvent) -> Outcome<()> {
        let key = TagId::from(tag);
        let stream = Stream::new(self.owner, tag.into()).dated(TOLD);
        match &self.world {
            World::Memory(months) => months.tag(stream, &event),
            World::Sqlite(store) => to_tag(store, (self.owner, key, event)).await?,
        }
        Ok(())
    }

    pub(super) async fn tagged(&self, name: &str) -> Outcome<Uuid> {
        let tag = new_id();
        self.tag(tag, ItemEvent::Created(Name::parse(name)?.into()))
            .await?;
        Ok(tag)
    }

    pub(super) async fn expense(&self, entry: Uuid, act: Act<'_>) -> Outcome<()> {
        let event = event::<ExpenseKind>(act)?;
        let entry = EntryId::from(entry);
        let stream = Stream::new(self.owner, entry).dated(TOLD);
        match &self.world {
            World::Memory(months) => months.entry(stream, &event),
            World::Sqlite(store) => to_expense(store, (self.owner, entry, event)).await?,
        }
        Ok(())
    }

    pub(super) async fn income(&self, entry: Uuid, act: Act<'_>) -> Outcome<()> {
        let event = event::<IncomeKind>(act)?;
        let entry = EntryId::from(entry);
        let stream = Stream::new(self.owner, entry).dated(TOLD);
        match &self.world {
            World::Memory(months) => months.entry(stream, &event),
            World::Sqlite(store) => to_income(store, (self.owner, entry, event)).await?,
        }
        Ok(())
    }

    pub(super) async fn month(&self, month: &str) -> Outcome<MonthReport> {
        let query = MonthQuery::new(self.owner, month.parse()?);
        match &self.world {
            World::Memory(months) => summed(months.clone(), query).await,
            World::Sqlite(store) => summed(SqliteMonths::new(store.clone()), query).await,
        }
    }
}

/// One scenario, run on each world.
pub(super) type Case = fn(World) -> Pin<Box<dyn Future<Output = Outcome<()>>>>;

/// Runs `case` on the fake and then on SQLite.
pub(super) fn both(case: Case) {
    run(case(memory())).unwrap().unwrap();
    run(async { case(sqlite().await?).await }).unwrap().unwrap();
}

impl World {
    pub(super) fn person(&self) -> Person {
        Person {
            world: self.clone(),
            owner: user(),
        }
    }
}

impl Person {
    pub(super) async fn spends(&self, spec: Spec, tags: &[Uuid]) -> Outcome<Uuid> {
        let entry = new_id();
        self.expense(entry, Act::Register(&spec, tags)).await?;
        Ok(entry)
    }

    pub(super) async fn earns(&self, spec: Spec, tags: &[Uuid]) -> Outcome<()> {
        self.income(new_id(), Act::Register(&spec, tags)).await
    }
}
