//! The isolation contract of `muninn-core` on expenses, and what only SQLite can show.

use std::sync::{Mutex, MutexGuard, PoisonError};

use muninn_core::event_store::{Cause, EventStream as _, StreamRef, StreamVersion};
use muninn_core::ids::UserId;
use muninn_core::testing::isolation::{Subject, check};
use muninn_entries::adapters::sqlite::ExpenseCodec;
use muninn_entries::application::{
    AccountFlows, EntryEdit, EntryRefusal, EntryRepository, ItemRepository,
};
use muninn_entries::domain::{
    Entry, EntryEvent, EntryId, EntryKey, EntryProfile, ExpenseKind, PlaceKind, TagKind,
};
use muninn_shared::store::read_models::Selection;

use super::entry_behaviours::edit;
use super::entry_support::{World, memory, missing, request, spent, sqlite, sqlite_over, store};
use super::support::{run, user};

/// Expenses as the contract sees them. There is no list yet (#17), so what a person is shown is
/// what they can read among the expenses made here.
struct Expenses<R, P, T, F> {
    world: World<R, P, T, F>,
    made: Mutex<Vec<EntryId>>,
}

impl<R, P, T, F> Expenses<R, P, T, F> {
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

impl<R, P, T, F> Subject for Expenses<R, P, T, F>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    type Key = EntryId;
    type Answer = Result<EntryProfile<ExpenseKind>, String>;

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
        let found = self.world.expenses.get(EntryKey::new(actor, record)).await;
        Ok(answer(found))
    }

    async fn change(&self, actor: UserId, record: EntryId) -> Result<Self::Answer, Cause> {
        let found = self.world.expenses.get(EntryKey::new(actor, record)).await;
        let seen = found.map_or(StreamVersion::FIRST, |entry| entry.version());
        let edit = EntryEdit::new(request(actor, record), seen);
        Ok(answer(self.world.expenses.void(edit).await))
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
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    let mut shown = Vec::new();
    for entry_id in made {
        let found = world.expenses.get(EntryKey::new(actor, entry_id)).await;
        shown.extend(found.ok().map(|_| entry_id));
    }
    shown
}

fn answer(
    result: Result<EntryProfile<ExpenseKind>, EntryRefusal>,
) -> Result<EntryProfile<ExpenseKind>, String> {
    result.map_err(|refusal| refusal.to_string())
}

#[test]
fn expenses_in_memory_keep_to_themselves() {
    let outcome = run(check(&Expenses::new(memory()), user(), user()));
    outcome.unwrap().unwrap();
}

#[test]
fn expenses_on_sqlite_keep_to_themselves() {
    let outcome = run(check(&Expenses::new(sqlite().unwrap()), user(), user()));
    outcome.unwrap().unwrap();
}

#[test]
fn a_rebuild_gives_the_same_expenses_and_sums() {
    let store = store().unwrap();
    let world = sqlite_over(&store);
    run(async {
        let ana = world.person().await.unwrap();
        let details = spent(ana, 10, "2026-02-01").unwrap();
        let first = world.register(ana, details).await.unwrap();
        let changed = spent(ana, 20, "2026-02-02").unwrap();
        let amended = world.expenses.amend(edit(&first), changed).await.unwrap();
        let details = spent(ana, 5, "2026-02-03").unwrap();
        let second = world.register(ana, details).await.unwrap();
        world.expenses.void(edit(&second)).await.unwrap();
        let sum = world.moved(ana).await.unwrap();
        store.rebuild(&Selection::All).await.unwrap();
        let after = world.expenses.get(amended.key()).await.unwrap();
        assert_eq!(after, amended);
        assert_eq!(world.moved(ana).await.unwrap(), sum);
    })
    .unwrap();
}

#[test]
fn the_stream_keeps_the_whole_history() {
    let store = store().unwrap();
    let world = sqlite_over(&store);
    run(async {
        let ana = world.person().await.unwrap();
        let details = spent(ana, 10, "2026-02-01").unwrap();
        let first = world.register(ana, details.clone()).await.unwrap();
        let changed = spent(ana, 20, "2026-02-02").unwrap();
        let amended = world
            .expenses
            .amend(edit(&first), changed.clone())
            .await
            .unwrap();
        world.expenses.void(edit(&amended)).await.unwrap();
        let events = store.events::<Entry<ExpenseKind>, _>(ExpenseCodec);
        let stream = StreamRef::new(ana.owner, first.key().entry_id());
        let history = events.load(stream).await.unwrap().into_events();
        let history: Vec<_> = history.into_iter().collect();
        let expected = [
            EntryEvent::Registered(details),
            EntryEvent::Amended(changed),
            EntryEvent::Voided,
        ];
        assert_eq!(history, expected);
    })
    .unwrap();
}
