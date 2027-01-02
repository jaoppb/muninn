//! What the refund use cases, and the purchases they refund, need from the outside.

use std::collections::HashMap;
use std::fmt;
use std::future::Future;
use std::sync::Arc;

use muninn_core::calendar::{CalendarDate, Clock, Instant};
use muninn_core::event_store::{EventContext, ExpectedVersion, StreamVersion};
use muninn_core::ids::UserId;

use crate::application::entry::Together;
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

/// When each voided refund of a purchase was voided.
#[derive(Debug, Clone, Default)]
pub struct VoidTimes(HashMap<RefundId, Instant>);

impl VoidTimes {
    /// Records that `refund` was voided at `happened`.
    pub fn record(&mut self, refund: RefundId, happened: Instant) {
        self.0.insert(refund, happened);
    }

    /// Records the time of `event` when it voids a refund.
    pub fn observe(&mut self, event: &RefundEvent, context: EventContext) {
        let voided = match event {
            RefundEvent::Voided(refund) => Some((*refund, context.occurred_at())),
            RefundEvent::Registered(_) | RefundEvent::Amended(..) => None,
        };
        self.0.extend(voided);
    }

    /// When `refund` was voided, `None` while it counts.
    #[must_use]
    pub fn time_of(&self, refund: RefundId) -> Option<Instant> {
        self.0.get(&refund).copied()
    }
}

/// The refunds of a purchase and the version of their stream, none before anything happened.
#[derive(Debug, Clone, Default)]
pub struct RefundStream {
    refunds: Refunds,
    version: Option<StreamVersion>,
    voided: VoidTimes,
}

impl RefundStream {
    /// `refunds` at `version`.
    #[must_use]
    pub fn new(refunds: Refunds, version: Option<StreamVersion>) -> Self {
        let voided = VoidTimes(HashMap::new());
        Self {
            refunds,
            version,
            voided,
        }
    }

    /// The same stream, with when its voided refunds were voided.
    #[must_use]
    pub fn voided_at(mut self, voided: VoidTimes) -> Self {
        self.voided = voided;
        self
    }

    /// When each voided refund was voided.
    #[must_use]
    pub const fn voided(&self) -> &VoidTimes {
        &self.voided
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

    /// Appends the event and what goes `with` it in one transaction, unless the stream or one
    /// `with` relies on moved.
    fn record(
        &self,
        change: RefundChange,
        with: Together,
    ) -> impl Future<Output = Result<(), WriteError>> + Send;
}

/// The day it is for a person, which their time zone decides.
pub trait Today: Send + Sync + 'static {
    /// The person's today.
    fn today(&self, owner: UserId) -> impl Future<Output = Result<CalendarDate, PortError>> + Send;
}

/// When a refund is recorded, and what day that is for the person.
pub struct RefundCalendar<D> {
    clock: Arc<dyn Clock>,
    days: D,
}

impl<D> RefundCalendar<D> {
    /// The instants of `clock`, and the days of `days`.
    #[must_use]
    pub const fn new(clock: Arc<dyn Clock>, days: D) -> Self {
        Self { clock, days }
    }

    pub(super) fn now(&self) -> Instant {
        self.clock.now()
    }

    pub(super) const fn days(&self) -> &D {
        &self.days
    }
}

impl<D> fmt::Debug for RefundCalendar<D> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RefundCalendar")
            .finish_non_exhaustive()
    }
}
