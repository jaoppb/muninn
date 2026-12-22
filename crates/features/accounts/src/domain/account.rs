//! The bank account aggregate. Its balance is not part of it: it is derived on read.

use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::Aggregate;
use muninn_core::money::Money;

use super::{AccountName, BankAccountId, Institution};

/// What an account held, and since which day. The currency of the balance is the account's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Opening {
    balance: Money,
    date: CalendarDate,
}

impl Opening {
    /// `balance` as of `date`.
    #[must_use]
    pub const fn new(balance: Money, date: CalendarDate) -> Self {
        Self { balance, date }
    }

    /// The balance, of any sign.
    #[must_use]
    pub const fn balance(&self) -> Money {
        self.balance
    }

    /// The first day whose entries change the balance.
    #[must_use]
    pub const fn date(&self) -> CalendarDate {
        self.date
    }
}

/// What an account is opened with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountDetails {
    name: AccountName,
    institution: Institution,
    opening: Opening,
}

impl AccountDetails {
    /// An account called `name` at `institution`.
    #[must_use]
    pub const fn new(name: AccountName, institution: Institution, opening: Opening) -> Self {
        Self {
            name,
            institution,
            opening,
        }
    }

    /// What the person calls it.
    #[must_use]
    pub const fn name(&self) -> &AccountName {
        &self.name
    }

    /// Where it is held.
    #[must_use]
    pub const fn institution(&self) -> &Institution {
        &self.institution
    }

    /// Its opening balance and date.
    #[must_use]
    pub const fn opening(&self) -> Opening {
        self.opening
    }
}

/// Whether an account accepts new entries and changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountState {
    /// It does.
    Open,
    /// It only keeps its history. There is no way back.
    Archived,
}

/// What happened to a bank account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccountEvent {
    /// The account came to exist.
    Opened(AccountDetails),
    /// It got another name.
    Renamed(AccountName),
    /// Its opening balance or date was mistyped and replaced.
    OpeningCorrected(Opening),
    /// It was closed to new entries.
    Archived,
}

/// A history that cannot be folded, or a change the account refuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AccountError {
    /// Something happened before the opening.
    #[error("the account was never opened")]
    Unopened,
    /// A second opening.
    #[error("the account is already open")]
    OpenedTwice,
    /// A change to an archived account.
    #[error("the account is archived")]
    Archived,
    /// The currency of an account never changes.
    #[error("the account holds another currency")]
    CurrencyMismatch,
}

/// A bank account as folded from its events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BankAccount {
    details: AccountDetails,
    state: AccountState,
}

impl BankAccount {
    /// An account that was just opened.
    #[must_use]
    pub const fn new(details: AccountDetails) -> Self {
        Self {
            details,
            state: AccountState::Open,
        }
    }

    /// Its name, institution and opening.
    #[must_use]
    pub const fn details(&self) -> &AccountDetails {
        &self.details
    }

    /// Whether it is archived.
    #[must_use]
    pub const fn state(&self) -> AccountState {
        self.state
    }

    const fn open(&self) -> Result<(), AccountError> {
        match self.state {
            AccountState::Open => Ok(()),
            AccountState::Archived => Err(AccountError::Archived),
        }
    }

    /// The event that renames the account, or `None` when it has this name.
    ///
    /// # Errors
    ///
    /// [`AccountError::Archived`].
    pub fn rename(&self, name: AccountName) -> Result<Option<AccountEvent>, AccountError> {
        self.open()?;
        let changed = (self.details.name != name).then_some(name);
        Ok(changed.map(AccountEvent::Renamed))
    }

    /// The event that replaces the opening, or `None` when it is this one.
    ///
    /// # Errors
    ///
    /// [`AccountError::Archived`] and [`AccountError::CurrencyMismatch`].
    pub fn correct(&self, opening: Opening) -> Result<Option<AccountEvent>, AccountError> {
        self.open()?;
        self.same_currency(opening)?;
        let changed = (self.details.opening != opening).then_some(opening);
        Ok(changed.map(AccountEvent::OpeningCorrected))
    }

    /// The event that archives the account.
    ///
    /// # Errors
    ///
    /// [`AccountError::Archived`].
    pub fn archive(&self) -> Result<AccountEvent, AccountError> {
        self.open()?;
        Ok(AccountEvent::Archived)
    }

    fn same_currency(&self, opening: Opening) -> Result<(), AccountError> {
        let held = self.details.opening.balance().currency();
        (held == opening.balance().currency())
            .then_some(())
            .ok_or(AccountError::CurrencyMismatch)
    }

    fn reopen(&mut self, opening: Opening) -> Result<(), AccountError> {
        self.same_currency(opening)?;
        self.details.opening = opening;
        Ok(())
    }

    /// This account after `event`.
    ///
    /// # Errors
    ///
    /// [`AccountError`] when `event` cannot follow.
    pub fn after(mut self, event: &AccountEvent) -> Result<Self, AccountError> {
        self.open()?;
        match event {
            AccountEvent::Opened(_) => return Err(AccountError::OpenedTwice),
            AccountEvent::Renamed(name) => self.details.name = name.clone(),
            AccountEvent::OpeningCorrected(opening) => self.reopen(*opening)?,
            AccountEvent::Archived => self.state = AccountState::Archived,
        }
        Ok(self)
    }
}

impl Aggregate for BankAccount {
    type Identity = BankAccountId;
    type Event = AccountEvent;
    type Error = AccountError;

    const STREAM_TYPE: &'static str = "accounts.bank_account";

    fn apply(state: Option<Self>, event: &AccountEvent) -> Result<Self, AccountError> {
        match (state, event) {
            (None, AccountEvent::Opened(details)) => Ok(Self::new(details.clone())),
            (None, _) => Err(AccountError::Unopened),
            (Some(account), _) => account.after(event),
        }
    }
}
