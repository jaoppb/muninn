//! What the use cases need from the outside.

use std::future::Future;

use muninn_core::event_store::{EventContext, ExpectedVersion};
use muninn_core::ids::UserId;

use super::{PageQuery, PortError, WriteError};
use crate::domain::{BankEvent, BankId, BankKey, BankProfile, NameKey};

/// One event to add to one bank.
#[derive(Debug, Clone)]
pub struct BankChange {
    key: BankKey,
    expected: ExpectedVersion,
    event: BankEvent,
    context: EventContext,
}

impl BankChange {
    /// The first event of the bank `key`, which must have no stream yet.
    #[must_use]
    pub const fn new(key: BankKey, event: BankEvent, context: EventContext) -> Self {
        Self {
            key,
            expected: ExpectedVersion::NoStream,
            event,
            context,
        }
    }

    /// The same change to a bank whose stream is at `expected`.
    #[must_use]
    pub const fn expecting(mut self, expected: ExpectedVersion) -> Self {
        self.expected = expected;
        self
    }

    /// Which bank.
    #[must_use]
    pub const fn key(&self) -> BankKey {
        self.key
    }

    /// Where its stream must be.
    #[must_use]
    pub const fn expected(&self) -> ExpectedVersion {
        self.expected
    }

    /// What happens to it.
    #[must_use]
    pub const fn event(&self) -> &BankEvent {
        &self.event
    }

    /// Who does it, when and why.
    #[must_use]
    pub const fn context(&self) -> EventContext {
        self.context
    }
}

/// The banks of every person.
pub trait Banks: Send + Sync + 'static {
    /// The bank with this id, whoever owns it.
    fn by_id(
        &self,
        bank_id: BankId,
    ) -> impl Future<Output = Result<Option<BankProfile>, PortError>> + Send;

    /// The bank of `owner` whose name folds to `name`, archived or not.
    fn named(
        &self,
        owner: UserId,
        name: &NameKey,
    ) -> impl Future<Output = Result<Option<BankProfile>, PortError>> + Send;

    /// Every bank of `owner`, archived or not, in no particular order.
    fn held(
        &self,
        owner: UserId,
    ) -> impl Future<Output = Result<Vec<BankProfile>, PortError>> + Send;

    /// Up to [`PageQuery::reach`] banks of `owner` that the query shows, A to Z by
    /// [`NameKey`]. A cursor that names none of their banks gives none.
    fn list(
        &self,
        owner: UserId,
        query: PageQuery,
    ) -> impl Future<Output = Result<Vec<BankProfile>, PortError>> + Send;

    /// Appends the event, unless the id or the name is taken or the stream moved.
    fn write(&self, change: BankChange) -> impl Future<Output = Result<(), WriteError>> + Send;
}
