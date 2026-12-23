//! What the handlers share: the store and the slices' use cases, wired to each other.

use std::sync::Arc;

use axum::extract::FromRef;
use muninn_accounts::adapters::AnyMovements;
use muninn_accounts::adapters::http::AccountService;
use muninn_accounts::adapters::sqlite::SqliteAccounts;
use muninn_accounts::application::AccountBook;
use muninn_core::calendar::Clock;
use muninn_entries::adapters::AnyStandings;
use muninn_entries::adapters::http::{ExpenseService, PlaceService, SourceService, TagService};
use muninn_entries::adapters::sqlite::{
    SqliteExpenses, SqliteFlows, SqlitePlaces, SqliteSources, SqliteTags,
};
use muninn_entries::application::{EntryBook, ItemBook, References};
use muninn_identity::adapters::http::Service;
use muninn_identity::adapters::sqlite::SqliteIdentity;
use muninn_identity::adapters::{Argon2Hasher, OsSecrets};
use muninn_identity::application::{
    Identity, Pepper, PortError, RegistrationMode, Settings, Tools,
};
use muninn_shared::clock::SystemClock;
use muninn_shared::config::Registration;
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::{PASSWORD_PEPPER, Store, Subkey};

use crate::movements::{BookStandings, EntryMovements};

/// The password pepper port over the store's subkey (ADR 0010).
struct StorePepper(Subkey);

impl Pepper for StorePepper {
    fn bytes(&self) -> &[u8] {
        self.0.bytes()
    }
}

/// The use cases of the `entries` slice over the store.
#[derive(Debug, Clone)]
struct Entries {
    tags: Arc<TagService>,
    places: Arc<PlaceService>,
    sources: Arc<SourceService>,
    expenses: Arc<ExpenseService>,
}

impl Entries {
    fn new(store: &Store, clock: Arc<dyn Clock>, accounts: Arc<AccountService>) -> Self {
        let expenses = expenses(store, clock.clone(), accounts);
        let tags = SqliteTags::new(store.clone());
        let places = SqlitePlaces::new(store.clone());
        let sources = SqliteSources::new(store.clone());
        Self {
            tags: Arc::new(ItemBook::new(tags, clock.clone())),
            places: Arc::new(ItemBook::new(places, clock.clone())),
            sources: Arc::new(ItemBook::new(sources, clock)),
            expenses,
        }
    }

    fn tags(&self) -> Arc<TagService> {
        Arc::clone(&self.tags)
    }

    fn places(&self) -> Arc<PlaceService> {
        Arc::clone(&self.places)
    }

    fn sources(&self) -> Arc<SourceService> {
        Arc::clone(&self.sources)
    }

    fn expenses(&self) -> Arc<ExpenseService> {
        Arc::clone(&self.expenses)
    }
}

fn expenses(
    store: &Store,
    clock: Arc<dyn Clock>,
    accounts: Arc<AccountService>,
) -> Arc<ExpenseService> {
    let standings = AnyStandings::new(BookStandings::new(accounts));
    let places = SqlitePlaces::new(store.clone());
    let references = References::new(places, SqliteTags::new(store.clone()), standings);
    let expenses = SqliteExpenses::new(store.clone());
    Arc::new(EntryBook::new(expenses, references, clock))
}

/// The state of the router.
#[derive(Debug, Clone)]
pub struct AppState {
    store: Store,
    identity: Arc<Service>,
    accounts: Arc<AccountService>,
    entries: Entries,
}

impl AppState {
    /// The identity use cases.
    #[must_use]
    pub fn identity(&self) -> &Service {
        &self.identity
    }

    pub(crate) fn shared_identity(&self) -> Arc<Service> {
        Arc::clone(&self.identity)
    }
}

impl FromRef<AppState> for Store {
    fn from_ref(state: &AppState) -> Self {
        state.store.clone()
    }
}

impl FromRef<AppState> for Arc<Service> {
    fn from_ref(state: &AppState) -> Self {
        Self::clone(&state.identity)
    }
}

impl FromRef<AppState> for Arc<TagService> {
    fn from_ref(state: &AppState) -> Self {
        state.entries.tags()
    }
}

impl FromRef<AppState> for Arc<PlaceService> {
    fn from_ref(state: &AppState) -> Self {
        state.entries.places()
    }
}

impl FromRef<AppState> for Arc<SourceService> {
    fn from_ref(state: &AppState) -> Self {
        state.entries.sources()
    }
}

impl FromRef<AppState> for Arc<ExpenseService> {
    fn from_ref(state: &AppState) -> Self {
        state.entries.expenses()
    }
}

impl FromRef<AppState> for Arc<AccountService> {
    fn from_ref(state: &AppState) -> Self {
        Self::clone(&state.accounts)
    }
}

fn accounts(store: Store, clock: Arc<dyn Clock>) -> Arc<AccountService> {
    let movements = AnyMovements::new(EntryMovements::new(SqliteFlows::new(store.clone())));
    let accounts = SqliteAccounts::new(store);
    Arc::new(AccountBook::new(accounts, movements, clock))
}

const fn mode(registration: Registration) -> RegistrationMode {
    match registration {
        Registration::Closed => RegistrationMode::Closed,
        Registration::Open => RegistrationMode::Open,
    }
}

/// Wires the slices over `store`.
///
/// # Errors
///
/// When the pepper cannot be derived or the first hash fails.
pub async fn state(store: Store, registration: Registration) -> Result<AppState, PortError> {
    state_with_clock(store, registration, Arc::new(SystemClock)).await
}

/// [`state`], with the slices reading the time from `clock`.
///
/// # Errors
///
/// When the pepper cannot be derived or the first hash fails.
pub async fn state_with_clock(
    store: Store,
    registration: Registration,
    clock: Arc<dyn Clock>,
) -> Result<AppState, PortError> {
    let pepper = store.subkey(PASSWORD_PEPPER);
    let pepper = pepper.ok_or_else(|| PortError::Failed("no password pepper".into()))?;
    let tools = Tools::new(Arc::clone(&clock), Arc::new(UuidV7Ids), Arc::new(OsSecrets));
    let identity = Identity::new(
        SqliteIdentity::new(store.clone()),
        Argon2Hasher::new(StorePepper(pepper)),
        Settings::new(tools, mode(registration)),
    );
    let accounts = accounts(store.clone(), Arc::clone(&clock));
    Ok(AppState {
        entries: Entries::new(&store, clock, Arc::clone(&accounts)),
        identity: Arc::new(identity.await?),
        accounts,
        store,
    })
}
