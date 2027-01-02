//! What the handlers share: the store and the slices' use cases, wired to each other.

use std::sync::Arc;

use axum::extract::FromRef;
use muninn_accounts::adapters::http::AccountService;
use muninn_accounts::adapters::sqlite::{SqliteAccounts, SqliteTransfers};
use muninn_accounts::adapters::{AnyBankDirectory, AnyMovements, Summed};
use muninn_accounts::application::{AccountBook, Neighbours};
use muninn_cards::adapters::sqlite::SqliteCards;
use muninn_core::calendar::Clock;
use muninn_entries::adapters::sqlite::SqliteFlows;
use muninn_identity::adapters::http::{Service, SharedPreferences};
use muninn_identity::adapters::sqlite::SqliteIdentity;
use muninn_identity::adapters::{Argon2Hasher, OsSecrets};
use muninn_identity::application::{
    Identity, Pepper, PortError, RegistrationMode, Settings, Tools,
};
use muninn_preferences::adapters::http::PreferenceService;
use muninn_reports::adapters::AnyDays;
use muninn_reports::adapters::sqlite::SqliteMonths;
use muninn_reports::application::Reports;
use muninn_shared::clock::SystemClock;
use muninn_shared::config::Registration;
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::{PASSWORD_PEPPER, Store, Subkey};

use crate::bank_directory::BookBanks;
use crate::cards::Records;
use crate::days::Calendar;
use crate::entries::Entries;
use crate::money_views::MoneyViews;
use crate::movements::{CardPayments, EntryMovements};
use crate::preferences::SessionView;
use crate::transfers::transfers;

/// The password pepper port over the store's subkey (ADR 0010).
struct StorePepper(Subkey);

impl Pepper for StorePepper {
    fn bytes(&self) -> &[u8] {
        self.0.bytes()
    }
}

/// The use cases about the people themselves.
#[derive(Debug, Clone)]
struct People {
    identity: Arc<Service>,
    preferences: Arc<PreferenceService>,
}

/// The state of the router.
#[derive(Debug, Clone)]
pub struct AppState {
    store: Store,
    people: People,
    money: MoneyViews,
    records: Records,
}

impl AppState {
    /// The identity use cases.
    #[must_use]
    pub fn identity(&self) -> &Service {
        &self.people.identity
    }

    /// The preference use cases.
    #[must_use]
    pub fn preferences(&self) -> &PreferenceService {
        &self.people.preferences
    }

    pub(crate) const fn money(&self) -> &MoneyViews {
        &self.money
    }

    pub(crate) const fn entries(&self) -> &Entries {
        self.records.entries()
    }

    pub(crate) const fn records(&self) -> &Records {
        &self.records
    }

    pub(crate) fn shared_preferences(&self) -> Arc<PreferenceService> {
        Arc::clone(&self.people.preferences)
    }

    pub(crate) fn shared_identity(&self) -> Arc<Service> {
        Arc::clone(&self.people.identity)
    }
}

impl FromRef<AppState> for Store {
    fn from_ref(state: &AppState) -> Self {
        state.store.clone()
    }
}

impl FromRef<AppState> for Arc<Service> {
    fn from_ref(state: &AppState) -> Self {
        Self::clone(&state.people.identity)
    }
}

impl FromRef<AppState> for Arc<PreferenceService> {
    fn from_ref(state: &AppState) -> Self {
        Self::clone(&state.people.preferences)
    }
}

impl FromRef<AppState> for SharedPreferences {
    fn from_ref(state: &AppState) -> Self {
        Arc::new(SessionView::new(state.shared_preferences()))
    }
}

fn accounts(store: Store, clock: Arc<dyn Clock>) -> Arc<AccountService> {
    let entries = EntryMovements::new(SqliteFlows::new(store.clone()));
    let cards = CardPayments::new(SqliteCards::new(store.clone()));
    let own = Summed::new(SqliteTransfers::new(store.clone()), cards);
    let movements = AnyMovements::new(Summed::new(entries, own));
    let banks = BookBanks::new(store.clone(), Arc::clone(&clock));
    let neighbours = Neighbours::new(movements, AnyBankDirectory::new(banks));
    let accounts = SqliteAccounts::new(store);
    Arc::new(AccountBook::new(accounts, neighbours, clock))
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
    let transfers = transfers(&store, Arc::clone(&clock));
    let months = SqliteMonths::new(store.clone());
    let calendar = Calendar::new(&store, clock);
    let reports = Arc::new(Reports::new(months, AnyDays::new(calendar.days())));
    let people = People {
        preferences: calendar.preferences(),
        identity: Arc::new(identity.await?),
    };
    Ok(AppState {
        records: Records::new(&store, &calendar, &accounts),
        people,
        money: MoneyViews::new(reports, accounts, transfers),
        store,
    })
}
