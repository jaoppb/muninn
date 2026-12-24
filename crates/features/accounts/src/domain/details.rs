//! What a bank account is opened with: its name, bank, opening, icon and color.

use muninn_core::calendar::CalendarDate;
use muninn_core::color::Color;
use muninn_core::icon::Icon;
use muninn_core::look::Look;
use muninn_core::money::Money;

use super::{AccountBank, AccountName};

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
    bank: AccountBank,
    opening: Opening,
    look: Look,
}

impl AccountDetails {
    /// An account called `name` at `bank`, with no icon or color.
    #[must_use]
    pub fn new(name: AccountName, bank: AccountBank, opening: Opening) -> Self {
        Self {
            name,
            bank,
            opening,
            look: Look::default(),
        }
    }

    /// The same account drawn as `icon`, or as the default of its kind.
    #[must_use]
    pub const fn drawn(mut self, icon: Option<Icon>) -> Self {
        self.look = self.look.drawn(icon);
        self
    }

    /// The same account in `color`, or in none.
    #[must_use]
    pub const fn tinted(mut self, color: Option<Color>) -> Self {
        self.look = self.look.tinted(color);
        self
    }

    /// The icon and color picked for it.
    #[must_use]
    pub const fn look(&self) -> Look {
        self.look
    }

    /// The color picked for it.
    #[must_use]
    pub const fn color(&self) -> Option<Color> {
        self.look.color()
    }

    /// The icon picked for it.
    #[must_use]
    pub const fn icon(&self) -> Option<Icon> {
        self.look.icon()
    }

    /// What the person calls it.
    #[must_use]
    pub const fn name(&self) -> &AccountName {
        &self.name
    }

    /// Where it is held.
    #[must_use]
    pub const fn bank(&self) -> &AccountBank {
        &self.bank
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
        self.look = self.look.drawn(icon);
    }

    pub(super) const fn retint(&mut self, color: Option<Color>) {
        self.look = self.look.tinted(color);
    }
}
