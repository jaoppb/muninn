//! What the transfer use cases need from the outside.

use std::future::Future;

use muninn_core::event_store::{EventContext, ExpectedVersion};
use muninn_core::ids::UserId;

use super::TransferQuery;
use crate::application::{PortError, WriteError};
use crate::domain::{TagId, TransferEvent, TransferId, TransferKey, TransferProfile};

/// One event to add to one transfer.
#[derive(Debug, Clone)]
pub struct TransferChange {
    key: TransferKey,
    expected: ExpectedVersion,
    event: TransferEvent,
    context: EventContext,
}

impl TransferChange {
    /// The first event of the transfer `key`, which must have no stream yet.
    #[must_use]
    pub const fn new(key: TransferKey, event: TransferEvent, context: EventContext) -> Self {
        Self {
            key,
            expected: ExpectedVersion::NoStream,
            event,
            context,
        }
    }

    /// The same change to a transfer whose stream is at `expected`.
    #[must_use]
    pub const fn expecting(mut self, expected: ExpectedVersion) -> Self {
        self.expected = expected;
        self
    }

    /// Which transfer.
    #[must_use]
    pub const fn key(&self) -> TransferKey {
        self.key
    }

    /// Where its stream must be.
    #[must_use]
    pub const fn expected(&self) -> ExpectedVersion {
        self.expected
    }

    /// What happens to it.
    #[must_use]
    pub const fn event(&self) -> &TransferEvent {
        &self.event
    }

    /// Who does it, when and why.
    #[must_use]
    pub const fn context(&self) -> EventContext {
        self.context
    }
}

/// The transfers of every person.
pub trait Transfers: Send + Sync + 'static {
    /// The transfer with this id, whoever owns it.
    fn by_id(
        &self,
        transfer_id: TransferId,
    ) -> impl Future<Output = Result<Option<TransferProfile>, PortError>> + Send;

    /// Up to [`TransferQuery::reach`] transfers that meet the query, newest date first, then
    /// highest id.
    fn list(
        &self,
        query: TransferQuery,
    ) -> impl Future<Output = Result<Vec<TransferProfile>, PortError>> + Send;

    /// Appends the event, unless the id is taken or the stream moved.
    fn write(&self, change: TransferChange) -> impl Future<Output = Result<(), WriteError>> + Send;
}

/// Whether a tag may be put on a transfer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TagStanding {
    /// It may.
    Active,
    /// It is archived, so no transfer can start using it.
    Archived,
}

/// The tags, which another slice owns.
pub trait TagStandings: Send + Sync + 'static {
    /// The standing of `owner`'s tag, `None` when they have none with this id.
    fn standing(
        &self,
        owner: UserId,
        tag: TagId,
    ) -> impl Future<Output = Result<Option<TagStanding>, PortError>> + Send;
}
