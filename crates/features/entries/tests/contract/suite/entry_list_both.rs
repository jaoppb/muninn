//! Both listings over the books of both kinds, sharing tags and accounts.

use std::sync::Arc;

use muninn_core::Uuid;
use muninn_core::calendar::Instant;
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::money::Currency;
use muninn_entries::adapters::memory::{MemoryPlaces, MemorySources, MemoryTags};
use muninn_entries::adapters::memory_entries::{MemoryExpenses, MemoryIncomes};
use muninn_entries::adapters::memory_listing::MemoryListing;
use muninn_entries::adapters::sqlite::{
    SqliteExpenses, SqliteIncomes, SqliteListing, SqlitePlaces, SqliteSources, SqliteTags,
};
use muninn_entries::application::{
    AccountStanding, EntryBook, EntryList, EntryListing, EntryPage, EntryQuery, EntryRefusal,
    EntryRepository, ItemBook, ItemRepository, ItemRequest, ListedKind, References,
};
use muninn_entries::domain::{
    AccountId, CounterpartyId, EntryKey, EntryKind, ExpenseKind, IncomeKind, ItemKey, Name,
    PlaceKind, SourceKind, TagId, TagKind,
};
use muninn_shared::clock::ManualClock;
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::events::MemoryStore;

use super::entry_accounts::Accounts;
use super::entry_behaviours::edit;
use super::entry_list_support::{Draft, Ledger};
use super::entry_support::{Person, request, store};
use super::support::Outcome;

type Book<R, P, T> = EntryBook<R, P, T, Accounts>;

/// The book of one kind with the names it points at.
pub(super) struct Kept<R, P, T> {
    entries: Book<R, P, T>,
    names: ItemBook<P>,
    tags: ItemBook<T>,
}

impl<R, P, T> Kept<R, P, T>
where
    R: EntryRepository,
    R::Kind: EntryKind<Counterparty = P::Kind>,
    P: ItemRepository,
    T: ItemRepository<Kind = TagKind>,
{
    async fn named(&self, owner: UserId, text: &str) -> Outcome<Uuid> {
        let fresh = Uuid::from(UuidV7Ids.generate::<TagId>());
        let item: CounterpartyId<R::Kind> = fresh.into();
        let request = ItemRequest::new(ItemKey::new(owner, item), UuidV7Ids.generate());
        self.names.create(request, Name::parse(text)?).await?;
        Ok(fresh)
    }

    async fn add(&self, draft: &Draft) -> Outcome<()> {
        let request = request(draft.owner, draft.entry_id);
        self.entries.register(request, draft.details()?).await?;
        Ok(())
    }
}

async fn voided<R, P, T>(entries: &Book<R, P, T>, key: EntryKey) -> Outcome<()>
where
    R: EntryRepository,
    R::Kind: EntryKind<Counterparty = P::Kind>,
    P: ItemRepository,
    T: ItemRepository<Kind = TagKind>,
{
    let Ok(entry) = entries.get(key).await else {
        return Ok(());
    };
    entries.void(edit(&entry)).await?;
    Ok(())
}

/// The books of both kinds and the list over them.
pub(super) struct Both<R, P, S, Q, T, L> {
    spent: Kept<R, P, T>,
    earned: Kept<S, Q, T>,
    list: EntryList<L, Accounts>,
    accounts: Accounts,
}

impl<R, P, S, Q, T, L> Ledger for Both<R, P, S, Q, T, L>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    S: EntryRepository<Kind = IncomeKind>,
    Q: ItemRepository<Kind = SourceKind>,
    T: ItemRepository<Kind = TagKind>,
    L: EntryListing,
{
    fn account(&self, owner: UserId) -> AccountId {
        let account = UuidV7Ids.generate();
        let person = Person {
            owner,
            account,
            counterparty: Uuid::nil(),
            tag: UuidV7Ids.generate(),
        };
        self.accounts
            .set(person, AccountStanding::open(Currency::BRL));
        account
    }

    async fn tag(&self, owner: UserId) -> Outcome<TagId> {
        let tag: TagId = UuidV7Ids.generate();
        let request = ItemRequest::new(ItemKey::new(owner, tag), UuidV7Ids.generate());
        let name = Name::parse(&tag.to_string())?;
        self.spent.tags.create(request, name).await?;
        Ok(tag)
    }

    async fn named(&self, draft: &Draft, text: &str) -> Outcome<Uuid> {
        match draft.kind {
            ListedKind::Expense => self.spent.named(draft.owner, text).await,
            ListedKind::Income => self.earned.named(draft.owner, text).await,
        }
    }

    async fn add(&self, draft: &Draft) -> Outcome<()> {
        match draft.kind {
            ListedKind::Expense => self.spent.add(draft).await,
            ListedKind::Income => self.earned.add(draft).await,
        }
    }

    async fn void(&self, kind: ListedKind, key: EntryKey) -> Outcome<()> {
        match kind {
            ListedKind::Expense => voided(&self.spent.entries, key).await,
            ListedKind::Income => voided(&self.earned.entries, key).await,
        }
    }

    async fn page(&self, query: EntryQuery) -> Result<EntryPage, EntryRefusal> {
        self.list.page(query).await
    }

    async fn page_of_account(
        &self,
        account: AccountId,
        query: EntryQuery,
    ) -> Result<EntryPage, EntryRefusal> {
        self.list.page_of_account(account, query).await
    }
}

pub(super) type MemoryBoth =
    Both<MemoryExpenses, MemoryPlaces, MemoryIncomes, MemorySources, MemoryTags, MemoryListing>;

pub(super) type SqliteBoth =
    Both<SqliteExpenses, SqlitePlaces, SqliteIncomes, SqliteSources, SqliteTags, SqliteListing>;

/// What the books of both kinds share.
struct Shared<T> {
    tags: T,
    accounts: Accounts,
}

fn kept<R, P, T>(entries: R, names: P, shared: &Shared<T>) -> Kept<R, P, T>
where
    R: EntryRepository,
    R::Kind: EntryKind<Counterparty = P::Kind>,
    P: ItemRepository + Clone,
    T: ItemRepository<Kind = TagKind> + Clone,
{
    let clock = Arc::new(ManualClock::new(Instant::from_unix_millis(1_000)));
    let accounts = shared.accounts.clone();
    let references = References::new(names.clone(), shared.tags.clone(), accounts);
    Kept {
        entries: EntryBook::new(entries, references, clock.clone()),
        names: ItemBook::new(names, clock.clone()),
        tags: ItemBook::new(shared.tags.clone(), clock),
    }
}

pub(super) fn memory_both() -> MemoryBoth {
    let events = MemoryStore::default();
    let shared = Shared {
        tags: MemoryTags::within(&events),
        accounts: Accounts::default(),
    };
    let (expenses, incomes) = (
        MemoryExpenses::within(&events),
        MemoryIncomes::within(&events),
    );
    let (places, sources) = (
        MemoryPlaces::within(&events),
        MemorySources::within(&events),
    );
    let listing = MemoryListing::new(expenses.clone(), incomes.clone())
        .naming(places.clone(), sources.clone());
    Both {
        spent: kept(expenses, places, &shared),
        earned: kept(incomes, sources, &shared),
        list: EntryList::new(listing, shared.accounts.clone()),
        accounts: shared.accounts,
    }
}

pub(super) fn sqlite_both() -> Outcome<SqliteBoth> {
    let store = store()?;
    let shared = Shared {
        tags: SqliteTags::new(store.clone()),
        accounts: Accounts::default(),
    };
    let expenses = SqliteExpenses::new(store.clone());
    let places = SqlitePlaces::new(store.clone());
    let incomes = SqliteIncomes::new(store.clone());
    let sources = SqliteSources::new(store.clone());
    Ok(Both {
        spent: kept(expenses, places, &shared),
        earned: kept(incomes, sources, &shared),
        list: EntryList::new(SqliteListing::new(store), shared.accounts.clone()),
        accounts: shared.accounts,
    })
}
