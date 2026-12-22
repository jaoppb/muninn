//! What the handlers share: the store and the slices' use cases, wired to each other.

use std::sync::Arc;

use axum::extract::FromRef;
use muninn_accounts::adapters::AnyMovements;
use muninn_accounts::adapters::http::AccountService;
use muninn_accounts::adapters::sqlite::SqliteAccounts;
use muninn_accounts::application::AccountBook;
use muninn_entries::adapters::http::TagService;
use muninn_entries::adapters::sqlite::SqliteTags;
use muninn_entries::application::TagBook;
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

use crate::movements::NoMovements;

/// The password pepper port over the store's subkey (ADR 0010).
struct StorePepper(Subkey);

impl Pepper for StorePepper {
    fn bytes(&self) -> &[u8] {
        self.0.bytes()
    }
}

/// The state of the router.
#[derive(Debug, Clone)]
pub struct AppState {
    store: Store,
    identity: Arc<Service>,
    tags: Arc<TagService>,
    accounts: Arc<AccountService>,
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
        Self::clone(&state.tags)
    }
}

impl FromRef<AppState> for Arc<AccountService> {
    fn from_ref(state: &AppState) -> Self {
        Self::clone(&state.accounts)
    }
}

fn accounts(store: Store) -> Arc<AccountService> {
    let movements = AnyMovements::new(NoMovements);
    let accounts = SqliteAccounts::new(store);
    Arc::new(AccountBook::new(accounts, movements, Arc::new(SystemClock)))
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
    let pepper = store.subkey(PASSWORD_PEPPER);
    let pepper = pepper.ok_or_else(|| PortError::Failed("no password pepper".into()))?;
    let tools = Tools::new(
        Arc::new(SystemClock),
        Arc::new(UuidV7Ids),
        Arc::new(OsSecrets),
    );
    let identity = Identity::new(
        SqliteIdentity::new(store.clone()),
        Argon2Hasher::new(StorePepper(pepper)),
        Settings::new(tools, mode(registration)),
    );
    let tags = TagBook::new(SqliteTags::new(store.clone()), Arc::new(SystemClock));
    Ok(AppState {
        tags: Arc::new(tags),
        identity: Arc::new(identity.await?),
        accounts: accounts(store.clone()),
        store,
    })
}
