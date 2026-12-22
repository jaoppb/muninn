//! What the use cases need from the outside.

use std::future::Future;

use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::{EventContext, ExpectedVersion};
use muninn_core::ids::UserId;
use muninn_core::money::{Currency, Money};

use super::{PageQuery, PortError, WriteError};
use crate::domain::{AccountEvent, AccountKey, AccountProfile, BankAccountId};

/// One event to add to one account.
#[derive(Debug, Clone)]
pub struct AccountChange {
    key: AccountKey,
    expected: ExpectedVersion,
    event: AccountEvent,
    context: EventContext,
}

impl AccountChange {
    /// The first event of the account `key`, which must have no stream yet.
    #[must_use]
    pub const fn new(key: AccountKey, event: AccountEvent, context: EventContext) -> Self {
        Self {
            key,
            expected: ExpectedVersion::NoStream,
            event,
            context,
        }
    }

    /// The same change to an account whose stream is at `expected`.
    #[must_use]
    pub const fn expecting(mut self, expected: ExpectedVersion) -> Self {
        self.expected = expected;
        self
    }

    /// Which account.
    #[must_use]
    pub const fn key(&self) -> AccountKey {
        self.key
    }

    /// Where its stream must be.
    #[must_use]
    pub const fn expected(&self) -> ExpectedVersion {
        self.expected
    }

    /// What happens to it.
    #[must_use]
    pub const fn event(&self) -> &AccountEvent {
        &self.event
    }

    /// Who does it, when and why.
    #[must_use]
    pub const fn context(&self) -> EventContext {
        self.context
    }
}

/// The bank accounts of every person.
pub trait Accounts: Send + Sync + 'static {
    /// The account with this id, whoever owns it.
    fn by_id(
        &self,
        account_id: BankAccountId,
    ) -> impl Future<Output = Result<Option<AccountProfile>, PortError>> + Send;

    /// Up to [`PageQuery::reach`] accounts of `owner`, archived or not, newest id first.
    fn list(
        &self,
        owner: UserId,
        query: PageQuery,
    ) -> impl Future<Output = Result<Vec<AccountProfile>, PortError>> + Send;

    /// Appends the event, unless the id is taken or the stream moved.
    fn write(&self, change: AccountChange) -> impl Future<Output = Result<(), WriteError>> + Send;
}

/// Which movements of which account a balance needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MovementWindow {
    key: AccountKey,
    from: CalendarDate,
    currency: Currency,
}

impl MovementWindow {
    /// What moved `key`, in `currency`, on `from` and later.
    #[must_use]
    pub const fn new(key: AccountKey, from: CalendarDate, currency: Currency) -> Self {
        Self {
            key,
            from,
            currency,
        }
    }

    /// The account and its owner.
    #[must_use]
    pub const fn key(&self) -> AccountKey {
        self.key
    }

    /// The first day that counts.
    #[must_use]
    pub const fn from(&self) -> CalendarDate {
        self.from
    }

    /// The currency of the account.
    #[must_use]
    pub const fn currency(&self) -> Currency {
        self.currency
    }
}

/// What entered and left an account, which other slices record.
pub trait Movements: Send + Sync + 'static {
    /// The sum of the movements in the window, money entering as positive and leaving as
    /// negative. It is zero in the window's currency when nothing moved.
    fn net(&self, window: MovementWindow) -> impl Future<Output = Result<Money, PortError>> + Send;
}
