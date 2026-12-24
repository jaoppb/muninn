//! The bank account aggregate. Its balance is not part of it: it is derived on read.

use muninn_core::calendar::Instant;
use muninn_core::color::Color;
use muninn_core::event_store::Aggregate;
use muninn_core::icon::Icon;

use super::{AccountDetails, AccountName, BankAccountId, Opening};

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
    /// It was given another icon, or none.
    IconChanged(Option<Icon>),
    /// It was given another color, or none.
    ColorChanged(Option<Color>),
}

impl AccountEvent {
    /// Since when an account is archived once this happened at `happened`, having been since `before`.
    #[must_use]
    pub const fn archival(&self, before: Option<Instant>, happened: Instant) -> Option<Instant> {
        match self {
            Self::Archived => Some(happened),
            _ => before,
        }
    }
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
        let changed = (*self.details.name() != name).then_some(name);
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
        let changed = (self.details.opening() != opening).then_some(opening);
        Ok(changed.map(AccountEvent::OpeningCorrected))
    }

    /// The event that changes the icon, or `None` when it has this one. An archived account
    /// changes its icon too.
    #[must_use]
    pub fn change_icon(&self, icon: Option<Icon>) -> Option<AccountEvent> {
        (self.details.icon() != icon).then_some(AccountEvent::IconChanged(icon))
    }

    /// The event that changes the color, or `None` when it has this one. An archived account
    /// changes its color too.
    #[must_use]
    pub fn change_color(&self, color: Option<Color>) -> Option<AccountEvent> {
        (self.details.color() != color).then_some(AccountEvent::ColorChanged(color))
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
        let held = self.details.opening().balance().currency();
        (held == opening.balance().currency())
            .then_some(())
            .ok_or(AccountError::CurrencyMismatch)
    }

    fn reopen(&mut self, opening: Opening) -> Result<(), AccountError> {
        self.same_currency(opening)?;
        self.details.reopen(opening);
        Ok(())
    }

    /// An archived account takes a new icon or color and nothing else.
    const fn accepts(&self, event: &AccountEvent) -> Result<(), AccountError> {
        match event {
            AccountEvent::IconChanged(_) | AccountEvent::ColorChanged(_) => Ok(()),
            _ => self.open(),
        }
    }

    /// This account after `event`.
    ///
    /// # Errors
    ///
    /// [`AccountError`] when `event` cannot follow.
    pub fn after(mut self, event: &AccountEvent) -> Result<Self, AccountError> {
        self.accepts(event)?;
        match event {
            AccountEvent::Opened(_) => return Err(AccountError::OpenedTwice),
            AccountEvent::Renamed(name) => self.details.rename(name.clone()),
            AccountEvent::OpeningCorrected(opening) => self.reopen(*opening)?,
            AccountEvent::Archived => self.state = AccountState::Archived,
            AccountEvent::IconChanged(icon) => self.details.redraw(*icon),
            AccountEvent::ColorChanged(color) => self.details.retint(*color),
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
