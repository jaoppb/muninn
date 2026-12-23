//! What the slices `accounts`, `cards` and `entries` need from each other.

use std::sync::Arc;

use muninn_accounts::adapters::http::AccountService;
use muninn_accounts::application::{MovementWindow, Movements, PortError, Standing};
use muninn_accounts::domain::{AccountKey, AccountState, BankAccountId};
use muninn_cards::adapters::http::CardService;
use muninn_core::Uuid;
use muninn_core::ids::UserId;
use muninn_core::money::Money;
use muninn_entries::application::{
    AccountFlows, AccountStanding, AccountStandings, Busy, FlowQuery, PortError as EntriesPortError,
};
use muninn_entries::domain::AccountId;

/// The movements of an account are the entries on it.
#[derive(Debug, Clone)]
pub struct EntryMovements<F>(F);

impl<F> EntryMovements<F> {
    /// Sums over `flows`.
    #[must_use]
    pub const fn new(flows: F) -> Self {
        Self(flows)
    }
}

fn to_accounts(error: EntriesPortError) -> PortError {
    match error {
        EntriesPortError::Busy(cause) => PortError::Busy(cause),
        EntriesPortError::Failed(cause) => PortError::Failed(cause),
    }
}

impl<F: AccountFlows> Movements for EntryMovements<F> {
    async fn net(&self, window: MovementWindow) -> Result<Money, PortError> {
        let key = window.key();
        let account = AccountId::from(Uuid::from(key.account_id()));
        let query = FlowQuery::new(key.owner(), account, window.from());
        let summed = self.0.net(query.in_currency(window.currency()));
        summed.await.map_err(to_accounts)
    }
}

/// Whether a person's account or card takes entries, asked of the `accounts` and `cards`
/// slices.
#[derive(Debug, Clone)]
pub struct BookStandings {
    accounts: Arc<AccountService>,
    cards: Arc<CardService>,
}

impl BookStandings {
    /// Asking `accounts` and `cards`.
    #[must_use]
    pub const fn new(accounts: Arc<AccountService>, cards: Arc<CardService>) -> Self {
        Self { accounts, cards }
    }

    /// The `cards` slice it asks.
    pub(crate) fn cards(&self) -> &CardService {
        &self.cards
    }
}

fn to_entries(error: PortError) -> EntriesPortError {
    match error {
        PortError::Busy(_) => EntriesPortError::Busy(Busy.into()),
        PortError::Failed(cause) => EntriesPortError::Failed(cause),
    }
}

const fn translated(found: Standing) -> AccountStanding {
    let standing = AccountStanding::open(found.currency());
    match found.state() {
        AccountState::Open => standing,
        AccountState::Archived => standing.archived(),
    }
}

impl AccountStandings for BookStandings {
    async fn standing(
        &self,
        owner: UserId,
        account: AccountId,
    ) -> Result<Option<AccountStanding>, EntriesPortError> {
        let account = BankAccountId::from(Uuid::from(account));
        let found = self
            .accounts
            .standing(AccountKey::new(owner, account))
            .await;
        Ok(found.map_err(to_entries)?.map(translated))
    }
}
