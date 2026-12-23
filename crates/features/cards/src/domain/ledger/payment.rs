//! One payment of a statement.

use muninn_core::calendar::CalendarDate;
use muninn_core::money::{Money, MoneyError};
use muninn_core::typed_id;

typed_id! {
    /// The id of a statement payment.
    PaymentId
}

typed_id! {
    /// The id of a bank account, which the `accounts` slice owns.
    PayingAccountId
}

/// Which account paid, and on which day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Funding {
    account: PayingAccountId,
    date: CalendarDate,
}

impl Funding {
    /// `account` on `date`.
    #[must_use]
    pub const fn new(account: PayingAccountId, date: CalendarDate) -> Self {
        Self { account, date }
    }

    /// The account.
    #[must_use]
    pub const fn account(&self) -> PayingAccountId {
        self.account
    }

    /// The day.
    #[must_use]
    pub const fn date(&self) -> CalendarDate {
        self.date
    }
}

/// What a payment moved to the next statement: the rest it covered, and the line it became with
/// its interest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Carry {
    covered: Money,
    line: Money,
}

impl Carry {
    /// `covered`, carried as `line`.
    #[must_use]
    pub const fn new(covered: Money, line: Money) -> Self {
        Self { covered, line }
    }

    /// The rest of the statement it settled.
    #[must_use]
    pub const fn covered(&self) -> Money {
        self.covered
    }

    /// The line on the next statement.
    #[must_use]
    pub const fn line(&self) -> Money {
        self.line
    }

    /// What the line adds to the rest.
    ///
    /// # Errors
    ///
    /// [`MoneyError`] when the currencies differ.
    pub fn interest(&self) -> Result<Money, MoneyError> {
        self.line.checked_sub(self.covered)
    }
}

/// The money of a payment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settlement {
    amount: Money,
    carry: Option<Carry>,
}

impl Settlement {
    /// `amount` paid, with what was carried.
    #[must_use]
    pub const fn new(amount: Money, carry: Option<Carry>) -> Self {
        Self { amount, carry }
    }

    /// What left the account.
    #[must_use]
    pub const fn amount(&self) -> Money {
        self.amount
    }

    /// What was carried.
    #[must_use]
    pub const fn carry(&self) -> Option<Carry> {
        self.carry
    }
}

/// Which payment, of the statement closing on which date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaymentKey {
    payment_id: PaymentId,
    closing: CalendarDate,
}

impl PaymentKey {
    /// The payment `payment_id` of the statement closing on `closing`.
    #[must_use]
    pub const fn new(payment_id: PaymentId, closing: CalendarDate) -> Self {
        Self {
            payment_id,
            closing,
        }
    }

    /// The payment.
    #[must_use]
    pub const fn payment_id(&self) -> PaymentId {
        self.payment_id
    }

    /// The closing date of its statement.
    #[must_use]
    pub const fn closing(&self) -> CalendarDate {
        self.closing
    }
}

/// A payment of the statement closing on a date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Payment {
    key: PaymentKey,
    funding: Funding,
    settlement: Settlement,
}

impl Payment {
    /// The payment `key`, paid from `funding`.
    #[must_use]
    pub const fn new(key: PaymentKey, funding: Funding, settlement: Settlement) -> Self {
        Self {
            key,
            funding,
            settlement,
        }
    }

    /// Its id.
    #[must_use]
    pub const fn payment_id(&self) -> PaymentId {
        self.key.payment_id
    }

    /// The closing date of the statement it pays.
    #[must_use]
    pub const fn closing(&self) -> CalendarDate {
        self.key.closing
    }

    /// Where the money came from.
    #[must_use]
    pub const fn funding(&self) -> Funding {
        self.funding
    }

    /// The money.
    #[must_use]
    pub const fn settlement(&self) -> Settlement {
        self.settlement
    }
}
