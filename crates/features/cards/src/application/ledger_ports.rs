//! What the statement use cases need from the outside, and what `accounts` asks of them.

use std::future::Future;

use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::{EventContext, ExpectedVersion, Guard, StreamVersion};
use muninn_core::ids::UserId;
use muninn_core::money::{Currency, Money};

use super::{PortError, WriteError};
use crate::domain::{CardKey, Ledger, LedgerEvent, PayingAccountId};

/// A card's ledger and the version of its stream, none before anything happened.
#[derive(Debug, Clone, Default)]
pub struct LedgerStream {
    ledger: Ledger,
    version: Option<StreamVersion>,
}

impl LedgerStream {
    /// `ledger` at `version`.
    #[must_use]
    pub const fn new(ledger: Ledger, version: Option<StreamVersion>) -> Self {
        Self { ledger, version }
    }

    /// The ledger.
    #[must_use]
    pub const fn ledger(&self) -> &Ledger {
        &self.ledger
    }

    /// Where its stream is.
    #[must_use]
    pub const fn expected(&self) -> ExpectedVersion {
        match self.version {
            Some(version) => ExpectedVersion::Exact(version),
            None => ExpectedVersion::NoStream,
        }
    }

    /// The version a statement of this card is shown at: 1 before anything happened, and one
    /// more with each event.
    #[must_use]
    pub fn shown(&self) -> StreamVersion {
        let next = self.version.and_then(|version| version.advanced_by(1));
        next.unwrap_or(StreamVersion::FIRST)
    }
}

/// One event to add to one card's ledger.
#[derive(Debug, Clone, Copy)]
pub struct LedgerChange {
    key: CardKey,
    expected: ExpectedVersion,
    event: LedgerEvent,
    context: EventContext,
}

impl LedgerChange {
    /// The first event of the ledger of `key`.
    #[must_use]
    pub const fn new(key: CardKey, event: LedgerEvent, context: EventContext) -> Self {
        Self {
            key,
            expected: ExpectedVersion::NoStream,
            event,
            context,
        }
    }

    /// The same change to a ledger whose stream is at `expected`.
    #[must_use]
    pub const fn expecting(mut self, expected: ExpectedVersion) -> Self {
        self.expected = expected;
        self
    }

    /// Which card.
    #[must_use]
    pub const fn key(&self) -> CardKey {
        self.key
    }

    /// Where its stream must be.
    #[must_use]
    pub const fn expected(&self) -> ExpectedVersion {
        self.expected
    }

    /// What happens.
    #[must_use]
    pub const fn event(&self) -> &LedgerEvent {
        &self.event
    }

    /// Who does it, when and why.
    #[must_use]
    pub const fn context(&self) -> EventContext {
        self.context
    }
}

/// The statement ledgers of every card.
pub trait Ledgers: Send + Sync + 'static {
    /// The ledger of the person's card, empty when nothing happened on it.
    fn ledger(&self, key: CardKey) -> impl Future<Output = Result<LedgerStream, PortError>> + Send;

    /// Appends the event, unless the stream moved or the stream `relied` on, when there is
    /// one, is no longer where it was seen. Both are checked in one transaction.
    fn record(
        &self,
        change: LedgerChange,
        relied: Option<Guard>,
    ) -> impl Future<Output = Result<(), WriteError>> + Send;
}

/// Whether an account can pay, and in which currency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PayingStanding {
    currency: Currency,
    availability: Availability,
    guard: Option<Guard>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Availability {
    Open,
    Archived,
}

impl PayingStanding {
    /// An open account in `currency`.
    #[must_use]
    pub const fn open(currency: Currency) -> Self {
        Self {
            currency,
            availability: Availability::Open,
            guard: None,
        }
    }

    /// The same, read from the account's stream as `guard` saw it.
    #[must_use]
    pub const fn seen_at(mut self, guard: Guard) -> Self {
        self.guard = Some(guard);
        self
    }

    /// The account's stream as it was when this was read, when the reader says.
    #[must_use]
    pub const fn guard(self) -> Option<Guard> {
        self.guard
    }

    /// The same, archived.
    #[must_use]
    pub const fn archived(mut self) -> Self {
        self.availability = Availability::Archived;
        self
    }

    /// Its currency.
    #[must_use]
    pub const fn currency(self) -> Currency {
        self.currency
    }

    /// Whether it is archived.
    #[must_use]
    pub const fn is_archived(self) -> bool {
        matches!(self.availability, Availability::Archived)
    }
}

/// The bank accounts, which another slice owns.
pub trait PayingAccounts: Send + Sync + 'static {
    /// The standing of `owner`'s account, `None` when they have none with this id.
    fn standing(
        &self,
        owner: UserId,
        account: PayingAccountId,
    ) -> impl Future<Output = Result<Option<PayingStanding>, PortError>> + Send;
}

/// Which payments a sum is over: those from one account of one person, from a day on, in one
/// currency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaidQuery {
    owner: UserId,
    account: PayingAccountId,
    from: CalendarDate,
    currency: Currency,
}

impl PaidQuery {
    /// What `owner` paid from `account` on `from` and later, in BRL until
    /// [`PaidQuery::in_currency`].
    #[must_use]
    pub const fn new(owner: UserId, account: PayingAccountId, from: CalendarDate) -> Self {
        Self {
            owner,
            account,
            from,
            currency: Currency::BRL,
        }
    }

    /// The same in `currency`.
    #[must_use]
    pub const fn in_currency(mut self, currency: Currency) -> Self {
        self.currency = currency;
        self
    }

    /// The person.
    #[must_use]
    pub const fn owner(&self) -> UserId {
        self.owner
    }

    /// The account.
    #[must_use]
    pub const fn account(&self) -> PayingAccountId {
        self.account
    }

    /// The first day that counts.
    #[must_use]
    pub const fn from(&self) -> CalendarDate {
        self.from
    }

    /// The currency.
    #[must_use]
    pub const fn currency(&self) -> Currency {
        self.currency
    }
}

/// What statement payments took from accounts.
pub trait AccountPayments: Send + Sync + 'static {
    /// The sum of the payments that count, zero or above.
    fn paid_from(&self, query: PaidQuery) -> impl Future<Output = Result<Money, PortError>> + Send;
}
