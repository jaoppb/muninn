//! The refunds of one purchase.

use muninn_core::event_store::Aggregate;

use super::{Refund, RefundDetails, RefundId, Refunded, Registration};
use crate::domain::{Amount, EntryId, EntryState, Posting};

/// What happened to the refunds of a purchase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefundEvent {
    /// A refund came to exist.
    Registered(Registration),
    /// The values of one were replaced.
    Amended(RefundId, RefundDetails),
    /// One stopped counting, for good.
    Voided(RefundId),
}

/// A history that cannot be folded, or a change a refund refuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum RefundError {
    /// No refund with this id on the purchase.
    #[error("there is no such refund")]
    Unknown,
    /// A second registration.
    #[error("the refund already exists")]
    RegisteredTwice,
    /// Changing a voided refund.
    #[error("the refund is voided")]
    Voided,
}

fn alone(refund: &Refund) -> Refunded {
    let details = refund.registration().details();
    let minor_units = i128::from(details.amount().money().minor_units());
    Refunded::new(minor_units, details.date())
}

fn added(one: Refunded, other: Refunded) -> Refunded {
    let minor_units = one.minor_units().saturating_add(other.minor_units());
    Refunded::new(minor_units, one.first().min(other.first()))
}

/// A purchase as it was and as it would be.
struct Change<'posting> {
    before: &'posting Posting,
    after: &'posting Posting,
}

impl Change<'_> {
    fn keeps(&self, refunded: Refunded) -> bool {
        let held = self.before.paid_from() == self.after.paid_from();
        let dated = self.after.date() <= refunded.first();
        let billed = i128::from(self.after.amount().money().minor_units());
        held && dated && refunded.minor_units() <= billed
    }
}

/// Every refund of one purchase, voided ones too.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Refunds(Vec<Refund>);

impl Refunds {
    /// Every refund, in the order registered.
    pub fn iter(&self) -> impl Iterator<Item = &Refund> {
        self.0.iter()
    }

    /// The refunds that count.
    pub fn active(&self) -> impl Iterator<Item = &Refund> {
        self.iter()
            .filter(|found| found.state() == EntryState::Active)
    }

    /// The refund `refund_id`.
    #[must_use]
    pub fn find(&self, refund_id: RefundId) -> Option<&Refund> {
        self.iter()
            .find(|found| found.registration().refund_id() == refund_id)
    }

    /// What counts, `None` when nothing does. `except` is left out.
    #[must_use]
    pub fn refunded(&self, except: Option<RefundId>) -> Option<Refunded> {
        let others = self
            .active()
            .filter(|found| Some(found.registration().refund_id()) != except);
        others.map(alone).reduce(added)
    }

    /// What of `bought` is left to refund, besides `except`.
    #[must_use]
    pub fn left_of(&self, bought: Amount, except: Option<RefundId>) -> i128 {
        let others = self.refunded(except).map_or(0, Refunded::minor_units);
        i128::from(bought.money().minor_units()).saturating_sub(others)
    }

    /// Whether the purchase may change from `before` to `after`: the card stays, no refund is
    /// dated before it and no more is refunded than it bills.
    #[must_use]
    pub fn allows(&self, before: &Posting, after: &Posting) -> bool {
        let change = Change { before, after };
        self.refunded(None)
            .is_none_or(|refunded| change.keeps(refunded))
    }

    fn register(&mut self, registration: &Registration) -> Result<(), RefundError> {
        let new = self.find(registration.refund_id()).is_none();
        new.then_some(()).ok_or(RefundError::RegisteredTwice)?;
        self.0.push(Refund::new(registration.clone()));
        Ok(())
    }

    fn counting(&mut self, refund_id: RefundId) -> Result<&mut Refund, RefundError> {
        let mut every = self.0.iter_mut();
        let found = every.find(|found| found.registration().refund_id() == refund_id);
        let found = found.ok_or(RefundError::Unknown)?;
        let active = found.state() == EntryState::Active;
        active.then_some(found).ok_or(RefundError::Voided)
    }

    fn restate(&mut self, refund_id: RefundId, details: &RefundDetails) -> Result<(), RefundError> {
        self.counting(refund_id)?.restate(details.clone());
        Ok(())
    }

    /// These after `event`.
    ///
    /// # Errors
    ///
    /// [`RefundError`] when `event` cannot follow.
    pub fn after(mut self, event: &RefundEvent) -> Result<Self, RefundError> {
        match event {
            RefundEvent::Registered(registration) => self.register(registration)?,
            RefundEvent::Amended(refund_id, details) => self.restate(*refund_id, details)?,
            RefundEvent::Voided(refund_id) => self.counting(*refund_id)?.void(),
        }
        Ok(self)
    }
}

impl Aggregate for Refunds {
    type Identity = EntryId;
    type Event = RefundEvent;
    type Error = RefundError;

    const STREAM_TYPE: &'static str = "entries.refund";

    fn apply(state: Option<Self>, event: &RefundEvent) -> Result<Self, RefundError> {
        state.unwrap_or_default().after(event)
    }
}
