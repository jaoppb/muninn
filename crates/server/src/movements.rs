//! What the slices `accounts`, `cards` and `entries` need from each other.

use std::sync::Arc;

use muninn_accounts::adapters::http::AccountService;
use muninn_accounts::application::{MovementWindow, Movements, PortError, Standing};
use muninn_accounts::domain::{AccountKey, AccountState, BankAccountId};
use muninn_cards::adapters::http::CardService;
use muninn_cards::application::{
    AccountPayments, PaidQuery, PayingAccounts, PayingStanding, PortError as CardsPortError,
};
use muninn_cards::domain::PayingAccountId;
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

/// The movements of an account are also the statement payments from it.
#[derive(Debug, Clone)]
pub struct CardPayments<P>(P);

impl<P> CardPayments<P> {
    /// Sums over `payments`.
    #[must_use]
    pub const fn new(payments: P) -> Self {
        Self(payments)
    }
}

impl<P: AccountPayments> Movements for CardPayments<P> {
    async fn net(&self, window: MovementWindow) -> Result<Money, PortError> {
        let key = window.key();
        let account = PayingAccountId::from(Uuid::from(key.account_id()));
        let query = PaidQuery::new(key.owner(), account, window.from());
        let paid = self.0.paid_from(query.in_currency(window.currency()));
        let paid = paid.await.map_err(from_cards)?;
        paid.checked_neg()
            .map_err(|error| PortError::Failed(error.into()))
    }
}

fn from_cards(error: CardsPortError) -> PortError {
    match error {
        CardsPortError::Busy(cause) => PortError::Busy(cause),
        CardsPortError::Failed(cause) => PortError::Failed(cause),
    }
}

/// Which account can pay a statement, asked of the `accounts` slice.
#[derive(Debug, Clone)]
pub struct BookPayers(Arc<AccountService>);

impl BookPayers {
    /// Asking `accounts`.
    #[must_use]
    pub const fn new(accounts: Arc<AccountService>) -> Self {
        Self(accounts)
    }
}

impl PayingAccounts for BookPayers {
    async fn standing(
        &self,
        owner: UserId,
        account: PayingAccountId,
    ) -> Result<Option<PayingStanding>, CardsPortError> {
        let account = BankAccountId::from(Uuid::from(account));
        let found = self.0.standing(AccountKey::new(owner, account)).await;
        let found = found.map_err(|error| match error {
            PortError::Busy(cause) => CardsPortError::Busy(cause),
            PortError::Failed(cause) => CardsPortError::Failed(cause),
        })?;
        Ok(found.map(paying))
    }
}

const fn paying(found: Standing) -> PayingStanding {
    let standing = PayingStanding::open(found.currency()).seen_at(found.guard());
    match found.state() {
        AccountState::Open => standing,
        AccountState::Archived => standing.archived(),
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
    let standing = AccountStanding::open(found.currency()).seen_at(found.guard());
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
