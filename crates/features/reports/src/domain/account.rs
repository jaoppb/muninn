//! What a month needs to know of a bank account.

use muninn_core::calendar::CalendarDate;
use muninn_core::calendar::Instant;
use muninn_core::color::Color;
use muninn_core::icon::Icon;
use muninn_core::look::Look;
use muninn_core::money::{Currency, Money};
use muninn_core::typed_id;

typed_id! {
    /// The id of a bank account, which the `accounts` slice owns.
    AccountId
}

/// A name as the slice that owns it recorded it. It never prints in `Debug`, because it is
/// personal data.
#[derive(Clone, PartialEq, Eq)]
pub struct Title(String);

impl Title {
    /// `text`, which its owner has validated.
    #[must_use]
    pub fn new(text: &str) -> Self {
        Self(text.to_owned())
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for Title {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Title(redacted)")
    }
}

/// Whether something is archived.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// It is not.
    Active,
    /// It is, and has been since this instant.
    Archived(Instant),
}

/// The current name and icon of an account or tag, and whether it is archived.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Label {
    title: Title,
    standing: Standing,
    look: Look,
}

impl Label {
    /// `title`, in `standing`, with no icon.
    #[must_use]
    pub const fn new(title: Title, standing: Standing) -> Self {
        Self {
            title,
            standing,
            look: Look::EMPTY,
        }
    }

    /// The same label drawn as `icon`, or as the default of its kind.
    #[must_use]
    pub fn drawn(self, icon: Option<Icon>) -> Self {
        let look = self.look.drawn(icon);
        Self { look, ..self }
    }

    /// The same label in `color`, or in none.
    #[must_use]
    pub fn tinted(self, color: Option<Color>) -> Self {
        let look = self.look.tinted(color);
        Self { look, ..self }
    }

    /// The color picked for it.
    #[must_use]
    pub const fn color(&self) -> Option<Color> {
        self.look.color()
    }

    /// The icon and color picked for it.
    #[must_use]
    pub const fn look(&self) -> Look {
        self.look
    }

    /// The icon.
    #[must_use]
    pub const fn icon(&self) -> Option<Icon> {
        self.look.icon()
    }

    /// The same label under `title`.
    #[must_use]
    pub fn renamed(self, title: Title) -> Self {
        Self { title, ..self }
    }

    /// The same label in `standing`.
    #[must_use]
    pub fn standing_as(self, standing: Standing) -> Self {
        Self { standing, ..self }
    }

    /// The name.
    #[must_use]
    pub const fn title(&self) -> &Title {
        &self.title
    }

    /// Whether it is archived.
    #[must_use]
    pub const fn standing(&self) -> Standing {
        self.standing
    }
}

/// What an account held and since which day.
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

    /// The balance.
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

/// A bank account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    key: AccountId,
    label: Label,
    opening: Opening,
}

impl Account {
    /// The account `account_id`.
    #[must_use]
    pub const fn new(account_id: AccountId, label: Label, opening: Opening) -> Self {
        Self {
            key: account_id,
            label,
            opening,
        }
    }

    /// Its id.
    #[must_use]
    pub const fn account_id(&self) -> AccountId {
        self.key
    }

    /// Its name and whether it is archived.
    #[must_use]
    pub const fn label(&self) -> &Label {
        &self.label
    }

    /// Its opening.
    #[must_use]
    pub const fn opening(&self) -> Opening {
        self.opening
    }

    /// Its currency.
    #[must_use]
    pub const fn currency(&self) -> Currency {
        self.opening.balance.currency()
    }
}
