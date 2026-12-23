//! Both listings over the books of both kinds, sharing tags and accounts.

use std::sync::Arc;

use muninn_core::Uuid;
use muninn_core::calendar::Instant;
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::money::{Currency, Money};
use muninn_entries::adapters::memory::{MemoryPlaces, MemorySources, MemoryTags};
use muninn_entries::adapters::memory_entries::{MemoryExpenses, MemoryIncomes};
use muninn_entries::adapters::memory_listing::MemoryListing;
use muninn_entries::adapters::sqlite::{
    SqliteExpenses, SqliteIncomes, SqliteListing, SqlitePlaces, SqliteSources, SqliteTags,
};
use muninn_entries::application::{
    AccountStanding, EntryBook, EntryList, EntryListing, EntryQuery, EntryRefusal, EntryRepository,
    ItemBook, ItemRepository, ItemRequest, ListedEntry, References,
};
use muninn_entries::domain::{
    AccountId, Amount, CounterpartyId, Description, EntryDetails, EntryId, EntryKey, EntryKind,
    EntryProfile, ItemKey, Name, Note, Posting, TagId, TagKind, TagSet,
};
use muninn_shared::clock::ManualClock;
use muninn_shared::ids::UuidV7Ids;

use super::entry_accounts::Accounts;
use super::entry_behaviours::edit;
use super::entry_support::{Person, request, store};
use super::support::Outcome;

/// What one entry of a test says.
#[derive(Clone)]
pub(super) struct Draft<'test> {
    pub(super) owner: UserId,
    pub(super) account: AccountId,
    pub(super) counterparty: Uuid,
    pub(super) date: &'test str,
    pub(super) tags: Vec<TagId>,
    pub(super) note: Option<&'test str>,
}

fn details<K: EntryKind>(draft: &Draft<'_>) -> Outcome<EntryDetails<K>> {
    let amount = Amount::new(Money::new(1, Currency::BRL))?;
    let posting = Posting::new(amount, draft.date.parse()?, draft.account);
    let counterparty: CounterpartyId<K> = draft.counterparty.into();
    let note = draft.note.map(Note::parse).transpose()?.flatten();
    let tags = TagSet::new(draft.tags.iter().copied())?;
    let description = Description::new(counterparty).noted(note).tagged(tags);
    Ok(EntryDetails::new(posting, description))
}

type Book<R, P, T> = EntryBook<R, P, T, Accounts>;

/// The book of one kind with the names it points at.
pub(super) struct Kept<R, P, T> {
    pub(super) entries: Book<R, P, T>,
    pub(super) names: ItemBook<P>,
    pub(super) tags: ItemBook<T>,
}

impl<R, P, T> Kept<R, P, T>
where
    R: EntryRepository,
    R::Kind: EntryKind<Counterparty = P::Kind>,
    P: ItemRepository,
    T: ItemRepository<Kind = TagKind>,
{
    /// A place or source of `owner` named `text`.
    pub(super) async fn named(&self, owner: UserId, text: &str) -> Outcome<Uuid> {
        let id = Uuid::from(UuidV7Ids.generate::<TagId>());
        let item: CounterpartyId<R::Kind> = id.into();
        let request = ItemRequest::new(ItemKey::new(owner, item), UuidV7Ids.generate());
        self.names.create(request, Name::parse(text)?).await?;
        Ok(id)
    }

    pub(super) async fn tag(&self, owner: UserId) -> Outcome<TagId> {
        let tag: TagId = UuidV7Ids.generate();
        let request = ItemRequest::new(ItemKey::new(owner, tag), UuidV7Ids.generate());
        self.tags
            .create(request, Name::parse(&tag.to_string())?)
            .await?;
        Ok(tag)
    }

    /// Registers `draft` under `id`.
    pub(super) async fn add(
        &self,
        id: EntryId,
        draft: &Draft<'_>,
    ) -> Outcome<EntryProfile<R::Kind>> {
        let request = request(draft.owner, id);
        Ok(self.entries.register(request, details(draft)?).await?)
    }

    pub(super) async fn void(&self, entry: &EntryProfile<R::Kind>) -> Outcome<()> {
        self.entries.void(edit(entry)).await?;
        Ok(())
    }

    pub(super) async fn read(&self, key: EntryKey) -> Result<EntryProfile<R::Kind>, EntryRefusal> {
        self.entries.get(key).await
    }
}

/// The books of both kinds and the list over them.
pub(super) struct Both<R, P, S, Q, T, L> {
    pub(super) spent: Kept<R, P, T>,
    pub(super) earned: Kept<S, Q, T>,
    pub(super) list: EntryList<L, Accounts>,
    pub(super) accounts: Accounts,
}

impl<R, P, S, Q, T, L: EntryListing> Both<R, P, S, Q, T, L> {
    /// An open account of `owner`.
    pub(super) fn account(&self, owner: UserId) -> AccountId {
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

    /// Every entry of one page, as ids.
    pub(super) async fn ids(&self, query: EntryQuery) -> Outcome<Vec<EntryId>> {
        let page = self.list.page(query).await?;
        Ok(page.items().iter().map(id_of).collect())
    }
}

pub(super) fn id_of(entry: &ListedEntry) -> EntryId {
    entry.position().entry_id()
}

pub(super) type MemoryBoth =
    Both<MemoryExpenses, MemoryPlaces, MemoryIncomes, MemorySources, MemoryTags, MemoryListing>;

fn kept<R, P, T>(entries: R, names: P, tags: T, accounts: &Accounts) -> Kept<R, P, T>
where
    R: EntryRepository,
    R::Kind: EntryKind<Counterparty = P::Kind>,
    P: ItemRepository + Clone,
    T: ItemRepository<Kind = TagKind> + Clone,
{
    let clock = Arc::new(ManualClock::new(Instant::from_unix_millis(1_000)));
    let references = References::new(names.clone(), tags.clone(), accounts.clone());
    Kept {
        entries: EntryBook::new(entries, references, clock.clone()),
        names: ItemBook::new(names, clock.clone()),
        tags: ItemBook::new(tags, clock),
    }
}

pub(super) fn memory_both() -> MemoryBoth {
    let accounts = Accounts::default();
    let (expenses, incomes) = (MemoryExpenses::default(), MemoryIncomes::default());
    let (places, sources) = (MemoryPlaces::default(), MemorySources::default());
    let tags = MemoryTags::default();
    let listing = MemoryListing::new(expenses.clone(), incomes.clone())
        .naming(places.clone(), sources.clone());
    Both {
        spent: kept(expenses, places, tags.clone(), &accounts),
        earned: kept(incomes, sources, tags, &accounts),
        list: EntryList::new(listing, accounts.clone()),
        accounts,
    }
}

pub(super) type SqliteBoth =
    Both<SqliteExpenses, SqlitePlaces, SqliteIncomes, SqliteSources, SqliteTags, SqliteListing>;

pub(super) fn sqlite_both() -> Outcome<SqliteBoth> {
    let store = store()?;
    let accounts = Accounts::default();
    let tags = SqliteTags::new(store.clone());
    let expenses = SqliteExpenses::new(store.clone());
    let places = SqlitePlaces::new(store.clone());
    let incomes = SqliteIncomes::new(store.clone());
    let sources = SqliteSources::new(store.clone());
    Ok(Both {
        spent: kept(expenses, places, tags.clone(), &accounts),
        earned: kept(incomes, sources, tags, &accounts),
        list: EntryList::new(SqliteListing::new(store), accounts.clone()),
        accounts,
    })
}
