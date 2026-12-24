//! A card's statements, as far as a month needs them.

use muninn_core::calendar::CalendarDate;
use muninn_core::money::Money;

use super::{Card, Share, StatementDue};

/// The rest of a statement carried to the next one, with its interest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Carried {
    covered: Money,
    interest: Money,
}

impl Carried {
    /// `covered` carried, costing `interest` more.
    #[must_use]
    pub const fn new(covered: Money, interest: Money) -> Self {
        Self { covered, interest }
    }

    /// The rest it settled.
    #[must_use]
    pub const fn covered(&self) -> Money {
        self.covered
    }

    /// What the next statement adds to that rest.
    #[must_use]
    pub const fn interest(&self) -> Money {
        self.interest
    }
}

/// One payment of a statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Paid {
    date: CalendarDate,
    amount: Money,
    carried: Option<Carried>,
}

impl Paid {
    /// `amount` paid on `date`, carrying `carried`.
    #[must_use]
    pub const fn new(date: CalendarDate, amount: Money, carried: Option<Carried>) -> Self {
        Self {
            date,
            amount,
            carried,
        }
    }

    /// The day.
    #[must_use]
    pub const fn date(&self) -> CalendarDate {
        self.date
    }

    /// What left the account.
    #[must_use]
    pub const fn amount(&self) -> Money {
        self.amount
    }

    /// What it carried to the next statement.
    #[must_use]
    pub const fn carried(&self) -> Option<Carried> {
        self.carried
    }
}

/// A line a statement got from one before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line {
    from: CalendarDate,
    carried: Carried,
}

impl Line {
    /// `carried` from the statement closing on `from`.
    #[must_use]
    pub const fn new(from: CalendarDate, carried: Carried) -> Self {
        Self { from, carried }
    }

    /// The closing date it came from.
    #[must_use]
    pub const fn from(&self) -> CalendarDate {
        self.from
    }

    /// What it holds.
    #[must_use]
    pub const fn carried(&self) -> Carried {
        self.carried
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Shares(Vec<Share>);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Lines(Vec<Line>);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Payments(Vec<Paid>);

/// What the purchases put on a statement: the shares a payment is divided over, and the amounts
/// that add up to what is owed, credits below zero.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Bills {
    shares: Shares,
    owed: Amounts,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Amounts(Vec<Money>);

/// What one statement is made of and what was paid on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sheet {
    closing: CalendarDate,
    bought: Bills,
    lines: Lines,
    paid: Payments,
}

impl Sheet {
    /// The statement closing on `closing`, with nothing on it.
    #[must_use]
    pub fn new(closing: CalendarDate) -> Self {
        Self {
            closing,
            bought: Bills::default(),
            lines: Lines::default(),
            paid: Payments::default(),
        }
    }

    /// Its closing date.
    #[must_use]
    pub const fn closing(&self) -> CalendarDate {
        self.closing
    }

    /// Puts a purchase on it.
    pub fn buy(&mut self, share: Share) {
        self.bought.shares.0.push(share);
    }

    /// Adds `amount` to what is owed on it, below zero for a credit.
    pub fn owe(&mut self, amount: Money) {
        self.bought.owed.0.push(amount);
    }

    /// Puts a carried line on it.
    pub fn carry(&mut self, line: Line) {
        self.lines.0.push(line);
    }

    /// Notes a payment of it.
    pub fn pay(&mut self, paid: Paid) {
        self.paid.0.push(paid);
    }

    /// Its purchases.
    #[must_use]
    pub fn bought(&self) -> &[Share] {
        &self.bought.shares.0
    }

    /// The amounts that add up to what is owed, without the carried lines.
    #[must_use]
    pub fn owed(&self) -> &[Money] {
        &self.bought.owed.0
    }

    /// The lines carried into it.
    #[must_use]
    pub fn lines(&self) -> &[Line] {
        &self.lines.0
    }

    /// Its payments.
    #[must_use]
    pub fn paid(&self) -> &[Paid] {
        &self.paid.0
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Sheets(Vec<Sheet>);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Dues(Vec<StatementDue>);

/// One card with its statements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardStatements {
    card: Card,
    sheets: Sheets,
    dues: Dues,
}

impl CardStatements {
    /// `card` with its statements and those that fall due.
    #[must_use]
    pub const fn new(card: Card, sheets: Vec<Sheet>, dues: Vec<StatementDue>) -> Self {
        Self {
            card,
            sheets: Sheets(sheets),
            dues: Dues(dues),
        }
    }

    /// The card.
    #[must_use]
    pub const fn card(&self) -> &Card {
        &self.card
    }

    /// Its statements.
    #[must_use]
    pub fn sheets(&self) -> &[Sheet] {
        &self.sheets.0
    }

    /// Those with an amount, whenever they fall due.
    #[must_use]
    pub fn dues(&self) -> &[StatementDue] {
        &self.dues.0
    }
}
