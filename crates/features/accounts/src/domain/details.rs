//! What a bank account is opened with: its name, institution, opening and icon.

use muninn_core::calendar::CalendarDate;
use muninn_core::icon::Icon;
use muninn_core::money::Money;

use super::{AccountName, Institution};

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
    icon: Option<Icon>,
}

impl AccountDetails {
    /// An account called `name` at `institution`, with no icon.
    #[must_use]
    pub const fn new(name: AccountName, institution: Institution, opening: Opening) -> Self {
        Self {
            name,
            institution,
            opening,
            icon: None,
        }
    }

    /// The same account drawn as `icon`, or as the default of its kind.
    #[must_use]
    pub const fn drawn(mut self, icon: Option<Icon>) -> Self {
        self.icon = icon;
        self
    }

    /// The icon picked for it.
    #[must_use]
    pub const fn icon(&self) -> Option<Icon> {
        self.icon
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

    pub(super) fn rename(&mut self, name: AccountName) {
        self.name = name;
    }

    pub(super) const fn reopen(&mut self, opening: Opening) {
        self.opening = opening;
    }

    pub(super) const fn redraw(&mut self, icon: Option<Icon>) {
        self.icon = icon;
    }
}
