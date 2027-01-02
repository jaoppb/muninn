//! The card purchase being refunded, and the refund as it was read.

use muninn_core::event_store::{Guard, StreamRef};

use super::{RefundRefusal, RefundRequest, RefundStream, RefundValues};
use crate::application::entry::Together;
use crate::domain::{CardId, Entry, EntryKey, EntryProfile, ExpenseKind, Refund, RefundId};

/// Values proposed for a refund; `except` is the refund being restated.
#[derive(Clone, Copy)]
pub(super) struct Proposed<'values> {
    values: &'values RefundValues,
    except: Option<RefundId>,
}

impl<'values> Proposed<'values> {
    pub(super) const fn new(values: &'values RefundValues, except: Option<RefundId>) -> Self {
        Self { values, except }
    }
}

/// A request adding an event to the refunds of a purchase.
pub(super) struct Appending {
    request: RefundRequest,
    purchase: EntryKey,
    stream: RefundStream,
    with: Together,
}

impl Appending {
    pub(super) fn new(request: RefundRequest, purchase: EntryKey, stream: RefundStream) -> Self {
        Self {
            request,
            purchase,
            stream,
            with: Together::default(),
        }
    }

    /// The same, written only while the streams of `guards` are where they were seen.
    pub(super) fn relying(mut self, guards: impl IntoIterator<Item = Guard>) -> Self {
        self.with = self.with.guarded(guards);
        self
    }

    pub(super) const fn request(&self) -> RefundRequest {
        self.request
    }

    pub(super) const fn purchase(&self) -> EntryKey {
        self.purchase
    }

    pub(super) const fn stream(&self) -> &RefundStream {
        &self.stream
    }

    /// What goes in the same transaction.
    pub(super) fn with(self) -> Together {
        self.with
    }
}

/// A refund as read before a change.
pub(super) struct Current {
    purchase: EntryKey,
    stream: RefundStream,
    refund: Refund,
    card: Option<Guard>,
}

/// A card purchase that can be refunded.
pub(super) struct Bought {
    purchase: EntryProfile<ExpenseKind>,
    card: CardId,
}

impl Bought {
    pub(super) const fn new(purchase: EntryProfile<ExpenseKind>, card: CardId) -> Self {
        Self { purchase, card }
    }

    pub(super) const fn purchase(&self) -> &EntryProfile<ExpenseKind> {
        &self.purchase
    }

    pub(super) const fn card(&self) -> CardId {
        self.card
    }

    /// The purchase's stream as it was read.
    pub(super) fn guard(&self) -> Guard {
        let key = self.purchase.key();
        let stream = StreamRef::<Entry<ExpenseKind>>::new(key.owner(), key.entry_id());
        Guard::held_at(stream, self.purchase.version())
    }

    /// Refuses values the purchase cannot take.
    pub(super) fn takes(
        &self,
        stream: &RefundStream,
        proposed: Proposed<'_>,
    ) -> Result<(), RefundRefusal> {
        let posting = self.purchase.entry().details().posting();
        let (values, currency) = (proposed.values, posting.amount().money().currency());
        let same = values.amount().money().currency() == currency;
        same.then_some(()).ok_or(RefundRefusal::Currency)?;
        let after = values.date() >= posting.date();
        after.then_some(()).ok_or(RefundRefusal::BeforePurchase)?;
        let left = stream.refunds().left_of(posting.amount(), proposed.except);
        let fits = i128::from(values.amount().money().minor_units()) <= left;
        fits.then_some(()).ok_or(RefundRefusal::ExceedsPurchase)
    }
}

impl Current {
    pub(super) const fn new(purchase: EntryKey, stream: RefundStream, refund: Refund) -> Self {
        Self {
            purchase,
            stream,
            refund,
            card: None,
        }
    }

    /// The same, its statement read from the card's stream as `card` saw it.
    pub(super) const fn read_at(mut self, card: Option<Guard>) -> Self {
        self.card = card;
        self
    }

    pub(super) const fn purchase(&self) -> EntryKey {
        self.purchase
    }

    pub(super) const fn stream(&self) -> &RefundStream {
        &self.stream
    }

    pub(super) const fn refund(&self) -> &Refund {
        &self.refund
    }

    pub(super) fn appending(self, request: RefundRequest) -> Appending {
        let current = self;
        Appending::new(request, current.purchase, current.stream).relying(current.card)
    }
}
