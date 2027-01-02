//! The use cases of the `entries` slice over the store, and how handlers reach them.

use std::sync::Arc;

use axum::extract::FromRef;
use muninn_core::calendar::Clock;
use muninn_entries::adapters::http::{
    EntryListService, ExpenseService, IncomeService, PlaceService, RefundService, SourceService,
    TagService,
};
use muninn_entries::adapters::sqlite::{
    SqliteExpenses, SqliteIncomes, SqliteInterest, SqliteListing, SqlitePlaces, SqliteSources,
    SqliteTags,
};
use muninn_entries::adapters::{AnyDays, AnyStandings, AnyTies};
use muninn_entries::application::{
    EntryBook, EntryList, InterestBook, ItemBook, References, RefundBook, RefundCalendar,
};
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::Store;

use crate::app::AppState;
use crate::confirming::LateRecurrences;
use crate::days::Calendar;
use crate::interest::InterestService;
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
    refunds: Arc<RefundService>,
}

/// The use cases of the `entries` slice over the store.
#[derive(Debug, Clone)]
pub struct Entries {
    items: Items,
    books: Books,
    interest: Arc<InterestService>,
}

/// The other slices, as the entries reach them.
#[derive(Debug, Clone)]
pub(crate) struct Around {
    standings: AnyStandings,
    ties: AnyTies,
}

impl Around {
    /// `payers` for bank accounts and cards, `recurrences` for the occurrence an entry confirms.
    pub(crate) fn new(payers: BookStandings, recurrences: LateRecurrences) -> Self {
        Self {
            standings: AnyStandings::new(payers),
            ties: AnyTies::new(recurrences),
        }
    }
}

impl Entries {
    /// The slice over `store`, asking `around` about bank accounts, cards and recurrences.
    #[must_use]
    pub(crate) fn new(store: &Store, calendar: &Calendar, around: Around) -> Self {
        let clock = calendar.clock();
        let standings = around.standings.clone();
        let items = items(store, &clock);
        let interest = InterestBook::new(
            SqliteInterest::new(store.clone()),
            Arc::clone(&items.tags),
            Arc::new(UuidV7Ids),
        );
        Self {
            interest: Arc::new(interest),
            items,
            books: Books {
                expenses: expenses(store, Arc::clone(&clock), around.clone()),
                refunds: refunds(store, calendar, standings.clone()),
                list: list(store, standings),
                incomes: incomes(store, clock, around),
            },
        }
    }

    pub(crate) fn interest(&self) -> Arc<InterestService> {
        Arc::clone(&self.interest)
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

    pub(crate) fn expenses(&self) -> Arc<ExpenseService> {
        Arc::clone(&self.books.expenses)
    }

    fn refunds(&self) -> Arc<RefundService> {
        Arc::clone(&self.books.refunds)
    }

    pub(crate) fn incomes(&self) -> Arc<IncomeService> {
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

fn expenses(store: &Store, clock: Arc<dyn Clock>, around: Around) -> Arc<ExpenseService> {
    let places = SqlitePlaces::new(store.clone());
    let references = References::new(places, SqliteTags::new(store.clone()), around.standings);
    let expenses = SqliteExpenses::new(store.clone());
    Arc::new(EntryBook::new(expenses, references, clock).tied_to(around.ties))
}

fn refunds(store: &Store, calendar: &Calendar, standings: AnyStandings) -> Arc<RefundService> {
    let expenses = SqliteExpenses::new(store.clone());
    let days = AnyDays::new(calendar.days());
    let calendar = RefundCalendar::new(calendar.clock(), days);
    Arc::new(RefundBook::new(expenses, standings, calendar))
}

fn incomes(store: &Store, clock: Arc<dyn Clock>, around: Around) -> Arc<IncomeService> {
    let sources = SqliteSources::new(store.clone());
    let references = References::new(sources, SqliteTags::new(store.clone()), around.standings);
    let incomes = SqliteIncomes::new(store.clone());
    Arc::new(EntryBook::new(incomes, references, clock).tied_to(around.ties))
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

impl FromRef<AppState> for Arc<RefundService> {
    fn from_ref(state: &AppState) -> Self {
        state.entries().refunds()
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
