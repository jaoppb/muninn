//! The use cases of the `entries` slice over the store, and how handlers reach them.

use std::sync::Arc;

use axum::extract::FromRef;
use muninn_accounts::adapters::http::AccountService;
use muninn_core::calendar::Clock;
use muninn_entries::adapters::AnyStandings;
use muninn_entries::adapters::http::{
    EntryListService, ExpenseService, IncomeService, PlaceService, SourceService, TagService,
};
use muninn_entries::adapters::sqlite::{
    SqliteExpenses, SqliteIncomes, SqliteListing, SqlitePlaces, SqliteSources, SqliteTags,
};
use muninn_entries::application::{EntryBook, EntryList, ItemBook, References};
use muninn_shared::store::Store;

use crate::app::AppState;
use crate::movements::BookStandings;

/// The named items of the `entries` slice.
#[derive(Debug, Clone)]
struct Items {
    tags: Arc<TagService>,
    places: Arc<PlaceService>,
    sources: Arc<SourceService>,
}

/// The books of each kind of entry.
#[derive(Debug, Clone)]
struct Books {
    expenses: Arc<ExpenseService>,
    incomes: Arc<IncomeService>,
    list: Arc<EntryListService>,
}

/// The use cases of the `entries` slice over the store.
#[derive(Debug, Clone)]
pub struct Entries {
    items: Items,
    books: Books,
}

impl Entries {
    /// The slice over `store`, asking `accounts` about bank accounts.
    pub fn new(store: &Store, clock: Arc<dyn Clock>, accounts: Arc<AccountService>) -> Self {
        let standings = AnyStandings::new(BookStandings::new(accounts));
        Self {
            items: items(store, &clock),
            books: Books {
                expenses: expenses(store, Arc::clone(&clock), standings.clone()),
                list: list(store, standings.clone()),
                incomes: incomes(store, clock, standings),
            },
        }
    }

    fn tags(&self) -> Arc<TagService> {
        Arc::clone(&self.items.tags)
    }

    fn places(&self) -> Arc<PlaceService> {
        Arc::clone(&self.items.places)
    }

    fn sources(&self) -> Arc<SourceService> {
        Arc::clone(&self.items.sources)
    }

    fn list(&self) -> Arc<EntryListService> {
        Arc::clone(&self.books.list)
    }

    fn expenses(&self) -> Arc<ExpenseService> {
        Arc::clone(&self.books.expenses)
    }

    fn incomes(&self) -> Arc<IncomeService> {
        Arc::clone(&self.books.incomes)
    }
}

fn items(store: &Store, clock: &Arc<dyn Clock>) -> Items {
    let tags = SqliteTags::new(store.clone());
    let places = SqlitePlaces::new(store.clone());
    let sources = SqliteSources::new(store.clone());
    Items {
        tags: Arc::new(ItemBook::new(tags, Arc::clone(clock))),
        places: Arc::new(ItemBook::new(places, Arc::clone(clock))),
        sources: Arc::new(ItemBook::new(sources, Arc::clone(clock))),
    }
}

fn expenses(store: &Store, clock: Arc<dyn Clock>, standings: AnyStandings) -> Arc<ExpenseService> {
    let places = SqlitePlaces::new(store.clone());
    let references = References::new(places, SqliteTags::new(store.clone()), standings);
    let expenses = SqliteExpenses::new(store.clone());
    Arc::new(EntryBook::new(expenses, references, clock))
}

fn incomes(store: &Store, clock: Arc<dyn Clock>, standings: AnyStandings) -> Arc<IncomeService> {
    let sources = SqliteSources::new(store.clone());
    let references = References::new(sources, SqliteTags::new(store.clone()), standings);
    let incomes = SqliteIncomes::new(store.clone());
    Arc::new(EntryBook::new(incomes, references, clock))
}

fn list(store: &Store, standings: AnyStandings) -> Arc<EntryListService> {
    Arc::new(EntryList::new(SqliteListing::new(store.clone()), standings))
}

impl FromRef<AppState> for Arc<TagService> {
    fn from_ref(state: &AppState) -> Self {
        state.entries().tags()
    }
}

impl FromRef<AppState> for Arc<PlaceService> {
    fn from_ref(state: &AppState) -> Self {
        state.entries().places()
    }
}

impl FromRef<AppState> for Arc<SourceService> {
    fn from_ref(state: &AppState) -> Self {
        state.entries().sources()
    }
}

impl FromRef<AppState> for Arc<ExpenseService> {
    fn from_ref(state: &AppState) -> Self {
        state.entries().expenses()
    }
}

impl FromRef<AppState> for Arc<IncomeService> {
    fn from_ref(state: &AppState) -> Self {
        state.entries().incomes()
    }
}

impl FromRef<AppState> for Arc<EntryListService> {
    fn from_ref(state: &AppState) -> Self {
        state.entries().list()
    }
}
