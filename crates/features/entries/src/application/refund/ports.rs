//! What the refund use cases, and the purchases they refund, need from the outside.

use std::future::Future;

use muninn_core::event_store::{EventContext, ExpectedVersion, StreamVersion};
use muninn_core::ids::UserId;

use crate::application::{PortError, WriteError};
use crate::domain::{EntryKey, RefundEvent, RefundId, Refunds};

/// A refund of one person.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefundKey {
    owner: UserId,
    refund_id: RefundId,
}

impl RefundKey {
    /// The refund `refund_id` of `owner`.
    #[must_use]
    pub const fn new(owner: UserId, refund_id: RefundId) -> Self {
        Self { owner, refund_id }
    }

    /// The person.
    #[must_use]
    pub const fn owner(&self) -> UserId {
        self.owner
    }

    /// Which refund.
    #[must_use]
    pub const fn refund_id(&self) -> RefundId {
        self.refund_id
    }
}

/// The refunds of a purchase and the version of their stream, none before anything happened.
#[derive(Debug, Clone, Default)]
pub struct RefundStream {
    refunds: Refunds,
    version: Option<StreamVersion>,
}

impl RefundStream {
    /// `refunds` at `version`.
    #[must_use]
    pub const fn new(refunds: Refunds, version: Option<StreamVersion>) -> Self {
        Self { refunds, version }
    }

    /// The refunds.
    #[must_use]
    pub const fn refunds(&self) -> &Refunds {
        &self.refunds
    }

    /// The version of the stream, none before anything happened.
    #[must_use]
    pub const fn version(&self) -> Option<StreamVersion> {
        self.version
    }

    /// Where the stream is, for an append.
    #[must_use]
    pub const fn expected(&self) -> ExpectedVersion {
        match self.version {
            Some(version) => ExpectedVersion::Exact(version),
            None => ExpectedVersion::NoStream,
        }
    }
}

/// One event to add to the refunds of one purchase.
#[derive(Debug, Clone)]
pub struct RefundChange {
    purchase: EntryKey,
    expected: ExpectedVersion,
    event: RefundEvent,
    context: EventContext,
}

impl RefundChange {
    /// The first event of the refunds of `purchase`.
    #[must_use]
    pub const fn new(purchase: EntryKey, event: RefundEvent, context: EventContext) -> Self {
        Self {
            purchase,
            expected: ExpectedVersion::NoStream,
            event,
            context,
        }
    }

    /// The same change to a stream at `expected`.
    #[must_use]
    pub const fn expecting(mut self, expected: ExpectedVersion) -> Self {
        self.expected = expected;
        self
    }

    /// The purchase.
    #[must_use]
    pub const fn purchase(&self) -> EntryKey {
        self.purchase
    }

    /// Where its stream must be.
    #[must_use]
    pub const fn expected(&self) -> ExpectedVersion {
        self.expected
    }

    /// What happens.
    #[must_use]
    pub const fn event(&self) -> &RefundEvent {
        &self.event
    }

    /// Who does it, when and why.
    #[must_use]
    pub const fn context(&self) -> EventContext {
        self.context
    }
}

/// The refunds of every purchase.
pub trait RefundRepository: Send + Sync + 'static {
    /// The refunds of the person's purchase, empty when there are none.
    fn refunds(
        &self,
        purchase: EntryKey,
    ) -> impl Future<Output = Result<RefundStream, PortError>> + Send;

    /// The purchase the refund is of, whoever owns it.
    fn purchase_of(
        &self,
        refund_id: RefundId,
    ) -> impl Future<Output = Result<Option<EntryKey>, PortError>> + Send;

    /// Appends the event, unless the stream moved.
    fn record(&self, change: RefundChange)
    -> impl Future<Output = Result<(), WriteError>> + Send;
}
