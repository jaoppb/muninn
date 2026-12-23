//! Both entry repositories, of either kind, with what they point at.

use std::collections::HashMap;
use std::future::{Future, ready};
use std::sync::{Arc, Mutex, PoisonError};

use muninn_core::Uuid;
use muninn_core::calendar::Instant;
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::money::{Currency, Money};
use muninn_entries::adapters::memory::{MemoryPlaces, MemorySources, MemoryTags};
use muninn_entries::adapters::memory_entries::{MemoryExpenses, MemoryIncomes};
use muninn_entries::adapters::sqlite::{
    ExpensesReadModel, IncomesReadModel, MIGRATIONS, PlacesReadModel, SourcesReadModel,
    SqliteExpenses, SqliteFlows, SqliteIncomes, SqlitePlaces, SqliteSources, SqliteTags,
    TagsReadModel,
};
use muninn_entries::application::{
    AccountFlows, AccountStanding, AccountStandings, EntryBook, EntryRefusal, EntryRepository,
    EntryRequest, FlowQuery, ItemBook, ItemRepository, ItemRequest, PortError, References,
};
use muninn_entries::domain::{
    AccountId, Amount, CounterpartyId, Description, EntryDetails, EntryId, EntryKey, EntryKind,
    EntryProfile, ItemKey, Name, Posting, TagId, TagKind, TagSet,
};
use muninn_shared::clock::ManualClock;
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::read_models::ReadModels;
use muninn_shared::store::{Sources, Store, StoreSettings};

use super::support::{Outcome, run, user};

type Owned = (UserId, AccountId);

/// The accounts of the test, by owner and id.
#[derive(Debug, Clone, Default)]
pub(super) struct Accounts(Arc<Mutex<HashMap<Owned, AccountStanding>>>);

impl Accounts {
    pub(super) fn set(&self, person: Person, standing: AccountStanding) {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.insert((person.owner, person.account), standing);
    }
}

impl AccountStandings for Accounts {
    fn standing(
        &self,
        owner: UserId,
        account: AccountId,
    ) -> impl Future<Output = Result<Option<AccountStanding>, PortError>> + Send {
        let all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        ready(Ok(all.get(&(owner, account)).copied()))
    }
}

type Book<R, P, T> = EntryBook<R, P, T, Accounts>;

/// Everything a test needs to record entries of one kind.
pub(super) struct World<R, P, T, F> {
    pub(super) entries: Book<R, P, T>,
    pub(super) counterparties: ItemBook<P>,
    pub(super) tags: ItemBook<T>,
    pub(super) accounts: Accounts,
    pub(super) flows: F,
}

pub(super) type Memory = World<MemoryExpenses, MemoryPlaces, MemoryTags, MemoryExpenses>;
pub(super) type Sqlite = World<SqliteExpenses, SqlitePlaces, SqliteTags, SqliteFlows>;
pub(super) type MemoryIn = World<MemoryIncomes, MemorySources, MemoryTags, MemoryIncomes>;
pub(super) type SqliteIn = World<SqliteIncomes, SqliteSources, SqliteTags, SqliteFlows>;

/// The repositories a world is built over.
pub(super) struct Parts<R, P, T, F> {
    entries: R,
    places: P,
    tags: T,
    flows: F,
}

fn world<R, P, T, F>(parts: Parts<R, P, T, F>) -> World<R, P, T, F>
where
    R: EntryRepository,
    R::Kind: EntryKind<Counterparty = P::Kind>,
    P: ItemRepository + Clone,
    T: ItemRepository<Kind = TagKind> + Clone,
{
    let clock = Arc::new(ManualClock::new(Instant::from_unix_millis(1_000)));
    let accounts = Accounts::default();
    let references = References::new(parts.places.clone(), parts.tags.clone(), accounts.clone());
    World {
        entries: EntryBook::new(parts.entries, references, clock.clone()),
        counterparties: ItemBook::new(parts.places, clock.clone()),
        tags: ItemBook::new(parts.tags, clock),
        accounts,
        flows: parts.flows,
    }
}

pub(super) fn memory() -> Memory {
    let entries = MemoryExpenses::default();
    world(Parts {
        flows: entries.clone(),
        entries,
        places: MemoryPlaces::default(),
        tags: MemoryTags::default(),
    })
}

pub(super) fn memory_incomes() -> MemoryIn {
    let entries = MemoryIncomes::default();
    world(Parts {
        flows: entries.clone(),
        entries,
        places: MemorySources::default(),
        tags: MemoryTags::default(),
    })
}

async fn opened(root: std::path::PathBuf) -> Outcome<Store> {
    tokio::fs::create_dir_all(&root).await?;
    let models = ReadModels::default()
        .with(TagsReadModel)?
        .with(PlacesReadModel)?
        .with(SourcesReadModel)?
        .with(ExpensesReadModel::default())?
        .with(IncomesReadModel::default())?;
    let settings = StoreSettings::new(root.join("muninn.db"), root.join("master.key"))
        .with_migrations(MIGRATIONS)
        .with_read_models(models);
    let opened = Store::open(settings, Sources::default()).await?;
    let store = opened.store().clone();
    store.behind_read_models().await?;
    Ok(store)
}

pub(super) fn store() -> Outcome<Store> {
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    run(opened(root.join(UuidV7Ids.next_uuid().to_string())))?
}

pub(super) fn sqlite_over(store: &Store) -> Sqlite {
    world(Parts {
        entries: SqliteExpenses::new(store.clone()),
        places: SqlitePlaces::new(store.clone()),
        tags: SqliteTags::new(store.clone()),
        flows: SqliteFlows::new(store.clone()),
    })
}

pub(super) fn sqlite() -> Outcome<Sqlite> {
    Ok(sqlite_over(&store()?))
}

pub(super) fn incomes_over(store: &Store) -> SqliteIn {
    world(Parts {
        entries: SqliteIncomes::new(store.clone()),
        places: SqliteSources::new(store.clone()),
        tags: SqliteTags::new(store.clone()),
        flows: SqliteFlows::new(store.clone()),
    })
}

pub(super) fn sqlite_incomes() -> Outcome<SqliteIn> {
    Ok(incomes_over(&store()?))
}

/// A person with an open BRL account, a counterparty (a place or a source) and a tag.
#[derive(Clone, Copy)]
pub(super) struct Person {
    pub(super) owner: UserId,
    pub(super) account: AccountId,
    pub(super) counterparty: Uuid,
    pub(super) tag: TagId,
}

impl<R, P, T, F> World<R, P, T, F>
where
    R: EntryRepository,
    R::Kind: EntryKind<Counterparty = P::Kind>,
    P: ItemRepository,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    pub(super) async fn person(&self) -> Outcome<Person> {
        self.person_of(user()).await
    }

    pub(super) async fn person_of(&self, owner: UserId) -> Outcome<Person> {
        let person = Person {
            owner,
            account: UuidV7Ids.generate(),
            counterparty: self.counterparty(owner).await?,
            tag: self.tag(owner).await?,
        };
        self.accounts
            .set(person, AccountStanding::open(Currency::BRL));
        Ok(person)
    }

    /// `person` paying from another open BRL account.
    pub(super) fn with_another_account(&self, person: Person) -> Person {
        let other = Person {
            account: UuidV7Ids.generate(),
            ..person
        };
        self.accounts
            .set(other, AccountStanding::open(Currency::BRL));
        other
    }

    pub(super) async fn counterparty(&self, owner: UserId) -> Outcome<Uuid> {
        let item: CounterpartyId<R::Kind> = Uuid::from(UuidV7Ids.generate::<TagId>()).into();
        let request = ItemRequest::new(ItemKey::new(owner, item), UuidV7Ids.generate());
        let name = Name::parse(&item.to_string())?;
        self.counterparties.create(request, name).await?;
        Ok(item.into())
    }

    pub(super) async fn tag(&self, owner: UserId) -> Outcome<TagId> {
        let tag: TagId = UuidV7Ids.generate();
        let request = ItemRequest::new(ItemKey::new(owner, tag), UuidV7Ids.generate());
        let name = Name::parse(&tag.to_string())?;
        self.tags.create(request, name).await?;
        Ok(tag)
    }

    pub(super) async fn register(
        &self,
        person: Person,
        details: EntryDetails<R::Kind>,
    ) -> Result<EntryProfile<R::Kind>, EntryRefusal> {
        let entry: EntryId = UuidV7Ids.generate();
        let request = request(person.owner, entry);
        self.entries.register(request, details).await
    }

    /// What the account of `person` moved since 2026-01-01.
    pub(super) async fn moved(&self, person: Person) -> Outcome<i64> {
        let from = "2026-01-01".parse()?;
        let query = FlowQuery::new(person.owner, person.account, from);
        Ok(self.flows.net(query).await?.minor_units())
    }
}

pub(super) fn request(owner: UserId, entry: EntryId) -> EntryRequest {
    EntryRequest::new(EntryKey::new(owner, entry), UuidV7Ids.generate())
}

pub(super) fn missing() -> EntryId {
    UuidV7Ids.generate()
}

/// An entry of `minor_units` BRL on `date`, with the person's account, counterparty and tag.
pub(super) fn spent<K: EntryKind>(
    person: Person,
    minor_units: i64,
    date: &str,
) -> Outcome<EntryDetails<K>> {
    let amount = Amount::new(Money::new(minor_units, Currency::BRL))?;
    let posting = Posting::new(amount, date.parse()?, person.account);
    let counterparty: CounterpartyId<K> = person.counterparty.into();
    let description = Description::new(counterparty).tagged(TagSet::new([person.tag])?);
    Ok(EntryDetails::new(posting, description))
}
