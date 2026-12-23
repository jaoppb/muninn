//! The isolation contract of `muninn-core` on entries, and what only SQLite can show.

use std::sync::{Mutex, MutexGuard, PoisonError};

use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::{Cause, EventStream as _, StreamRef, StreamVersion};
use muninn_core::ids::UserId;
use muninn_core::testing::isolation::{Subject, check};
use muninn_entries::adapters::sqlite::SqliteEntryKind;
use muninn_entries::application::{
    AccountFlows, EntryEdit, EntryRefusal, EntryRepository, FlowQuery, ItemRepository,
};
use muninn_entries::domain::{
    AccountId, Entry, EntryEvent, EntryId, EntryKey, EntryKind, EntryProfile, TagKind,
};
use muninn_shared::store::Store;
use muninn_shared::store::read_models::Selection;

use super::entry_behaviours::edit;
use super::entry_support::{
    World, incomes_over, memory, memory_incomes, missing, request, spent, sqlite, sqlite_incomes,
    sqlite_over, store,
};
use super::support::{run, user};

/// Entries of one kind as the contract sees them. The list of both kinds has its own
/// contract; here what a person is shown is what they can read among the entries made here.
struct Entries<R, P, T, F> {
    world: World<R, P, T, F>,
    made: Mutex<Vec<EntryId>>,
}

impl<R, P, T, F> Entries<R, P, T, F> {
    fn made(&self) -> MutexGuard<'_, Vec<EntryId>> {
        self.made.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn new(world: World<R, P, T, F>) -> Self {
        Self {
            world,
            made: Mutex::default(),
        }
    }
}

impl<R, P, T, F> Subject for Entries<R, P, T, F>
where
    R: EntryRepository,
    R::Kind: EntryKind<Counterparty = P::Kind>,
    P: ItemRepository,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    type Key = EntryId;
    type Answer = Result<EntryProfile<R::Kind>, String>;

    async fn create(&self, owner: UserId) -> Result<EntryId, Cause> {
        let person = self.world.person_of(owner).await?;
        let details = spent(person, 1, "2026-02-01")?;
        let entry = self.world.register(person, details).await?;
        let entry_id = entry.key().entry_id();
        self.made().push(entry_id);
        Ok(entry_id)
    }

    fn missing(&self) -> EntryId {
        missing()
    }

    async fn read(&self, actor: UserId, record: EntryId) -> Result<Self::Answer, Cause> {
        let found = self.world.entries.get(EntryKey::new(actor, record)).await;
        Ok(answer(found))
    }

    async fn change(&self, actor: UserId, record: EntryId) -> Result<Self::Answer, Cause> {
        let found = self.world.entries.get(EntryKey::new(actor, record)).await;
        let seen = found.map_or(StreamVersion::FIRST, |entry| entry.version());
        let edit = EntryEdit::new(request(actor, record), seen);
        Ok(answer(self.world.entries.void(edit).await))
    }

    async fn list(&self, actor: UserId) -> Result<Vec<EntryId>, Cause> {
        let made = self.made().clone();
        Ok(readable(&self.world, actor, made).await)
    }
}

async fn readable<R, P, T, F>(
    world: &World<R, P, T, F>,
    actor: UserId,
    made: Vec<EntryId>,
) -> Vec<EntryId>
where
    R: EntryRepository,
    R::Kind: EntryKind<Counterparty = P::Kind>,
    P: ItemRepository,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    let mut shown = Vec::new();
    for entry_id in made {
        let found = world.entries.get(EntryKey::new(actor, entry_id)).await;
        shown.extend(found.ok().map(|_| entry_id));
    }
    shown
}

fn answer<K: EntryKind>(
    result: Result<EntryProfile<K>, EntryRefusal>,
) -> Result<EntryProfile<K>, String> {
    result.map_err(|refusal| refusal.to_string())
}

#[test]
fn expenses_in_memory_keep_to_themselves() {
    let outcome = run(check(&Entries::new(memory()), user(), user()));
    outcome.unwrap().unwrap();
}

#[test]
fn expenses_on_sqlite_keep_to_themselves() {
    let outcome = run(check(&Entries::new(sqlite().unwrap()), user(), user()));
    outcome.unwrap().unwrap();
}

#[test]
fn incomes_in_memory_keep_to_themselves() {
    let subject = Entries::new(memory_incomes());
    run(check(&subject, user(), user())).unwrap().unwrap();
}

#[test]
fn incomes_on_sqlite_keep_to_themselves() {
    let subject = Entries::new(sqlite_incomes().unwrap());
    run(check(&subject, user(), user())).unwrap().unwrap();
}

/// An amended entry and a voided one, and what the account moved.
async fn changed_and_voided<R, P, T, F>(world: &World<R, P, T, F>) -> (EntryProfile<R::Kind>, i64)
where
    R: EntryRepository,
    R::Kind: EntryKind<Counterparty = P::Kind>,
    P: ItemRepository,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    let ana = world.person().await.unwrap();
    let details = spent(ana, 10, "2026-02-01").unwrap();
    let first = world.register(ana, details).await.unwrap();
    let changed = spent(ana, 20, "2026-02-02").unwrap();
    let amended = world.entries.amend(edit(&first), changed).await.unwrap();
    let details = spent(ana, 5, "2026-02-03").unwrap();
    let second = world.register(ana, details).await.unwrap();
    world.entries.void(edit(&second)).await.unwrap();
    (amended, world.moved(ana).await.unwrap())
}

async fn rebuilt<R, P, T, F>(world: World<R, P, T, F>, store: &Store)
where
    R: EntryRepository,
    R::Kind: EntryKind<Counterparty = P::Kind>,
    P: ItemRepository,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    let (amended, sum) = changed_and_voided(&world).await;
    store.rebuild(&Selection::All).await.unwrap();
    let after = world.entries.get(amended.key()).await.unwrap();
    assert_eq!(after, amended);
    let query = FlowQuery::new(amended.key().owner(), account_of(&amended), january());
    assert_eq!(world.flows.net(query).await.unwrap().minor_units(), sum);
}

fn account_of<K: EntryKind>(entry: &EntryProfile<K>) -> AccountId {
    let source = entry.entry().details().posting().paid_from();
    source.account().unwrap()
}

fn january() -> CalendarDate {
    "2026-01-01".parse().unwrap()
}

#[test]
fn a_rebuild_gives_the_same_entries_and_sums() {
    let store = store().unwrap();
    run(rebuilt(sqlite_over(&store), &store)).unwrap();
    run(rebuilt(incomes_over(&store), &store)).unwrap();
}

async fn history<R, P, T, F>(world: World<R, P, T, F>, store: &Store)
where
    R: EntryRepository,
    R::Kind: SqliteEntryKind<Counterparty = P::Kind>,
    P: ItemRepository,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    let ana = world.person().await.unwrap();
    let details = spent(ana, 10, "2026-02-01").unwrap();
    let first = world.register(ana, details.clone()).await.unwrap();
    let changed: muninn_entries::domain::EntryDetails<R::Kind> =
        spent(ana, 20, "2026-02-02").unwrap();
    let amend = world.entries.amend(edit(&first), changed.clone());
    let amended = amend.await.unwrap();
    world.entries.void(edit(&amended)).await.unwrap();
    let codec = <R::Kind as SqliteEntryKind>::Codec::default();
    let events = store.events::<Entry<R::Kind>, _>(codec);
    let stream = StreamRef::new(ana.owner, first.key().entry_id());
    let history = events.load(stream).await.unwrap().into_events();
    let history: Vec<_> = history.into_iter().collect();
    let expected = [
        EntryEvent::Registered(details),
        EntryEvent::Amended(changed),
        EntryEvent::Voided,
    ];
    assert_eq!(history, expected);
}

#[test]
fn the_stream_keeps_the_whole_history() {
    let store = store().unwrap();
    run(history(sqlite_over(&store), &store)).unwrap();
    run(history(incomes_over(&store), &store)).unwrap();
}
