//! What the refund use cases are asked and what they answer.

use muninn_core::calendar::{CalendarDate, Instant};
use muninn_core::event_store::StreamVersion;
use muninn_core::ids::CorrelationId;
use muninn_core::money::InstallmentRefund;
use muninn_core::text::Note;

use super::RefundKey;
use crate::domain::{Amount, EntryId, EntryKey, Refund, RefundDetails, RefundTerms};

/// The request changing a refund, and the request it belongs to.
#[derive(Debug, Clone, Copy)]
pub struct RefundRequest {
    key: RefundKey,
    correlation: CorrelationId,
}

impl RefundRequest {
    pub(super) const fn key(&self) -> RefundKey {
        self.key
    }

    pub(super) const fn correlation(&self) -> CorrelationId {
        self.correlation
    }

    /// A request about `key`.
    #[must_use]
    pub const fn new(key: RefundKey, correlation: CorrelationId) -> Self {
        Self { key, correlation }
    }
}

/// What the person states about a refund. Without a rule, a new one takes the card's and an
/// amended one keeps its own.
#[derive(Debug, Clone)]
pub struct RefundValues {
    amount: Amount,
    date: CalendarDate,
    rule: Option<InstallmentRefund>,
    note: Option<Note>,
}

impl RefundValues {
    pub(super) const fn amount(&self) -> Amount {
        self.amount
    }

    pub(super) const fn date(&self) -> CalendarDate {
        self.date
    }

    /// `amount` on `date`, with no rule and no note.
    #[must_use]
    pub const fn new(amount: Amount, date: CalendarDate) -> Self {
        Self {
            amount,
            date,
            rule: None,
            note: None,
        }
    }

    /// The same refunding installments by `rule`.
    #[must_use]
    pub const fn ruled(mut self, rule: Option<InstallmentRefund>) -> Self {
        self.rule = rule;
        self
    }

    /// The same with `note`.
    #[must_use]
    pub fn noted(mut self, note: Option<Note>) -> Self {
        self.note = note;
        self
    }

    pub(super) fn details(&self, rule: InstallmentRefund) -> RefundDetails {
        let terms = RefundTerms::new(self.rule.unwrap_or(rule), self.note.clone());
        RefundDetails::new(self.amount, self.date, terms)
    }
}

/// A change to the refund, at the version the person saw.
#[derive(Debug, Clone, Copy)]
pub struct Amendment {
    request: RefundRequest,
    seen: StreamVersion,
}

impl Amendment {
    pub(super) const fn request(&self) -> RefundRequest {
        self.request
    }

    pub(super) const fn seen(&self) -> StreamVersion {
        self.seen
    }

    /// `request` having seen `seen`.
    #[must_use]
    pub const fn new(request: RefundRequest, seen: StreamVersion) -> Self {
        Self { request, seen }
    }
}

/// A refund as it stands, and the version of its purchase's refunds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefundProfile {
    purchase: EntryKey,
    refund: Refund,
    version: StreamVersion,
    voided_at: Option<Instant>,
}

impl RefundProfile {
    pub(super) const fn new(purchase: EntryKey, refund: Refund, version: StreamVersion) -> Self {
        Self {
            purchase,
            refund,
            version,
            voided_at: None,
        }
    }

    /// The same refund, voided since `voided_at`.
    #[must_use]
    pub(super) const fn since(mut self, voided_at: Option<Instant>) -> Self {
        self.voided_at = voided_at;
        self
    }

    /// When it was voided, `None` while it counts.
    #[must_use]
    pub const fn voided_at(&self) -> Option<Instant> {
        self.voided_at
    }

    /// The purchase it refunds.
    #[must_use]
    pub const fn purchase(&self) -> EntryKey {
        self.purchase
    }

    /// The refund.
    #[must_use]
    pub const fn refund(&self) -> &Refund {
        &self.refund
    }

    /// The version an action on it names.
    #[must_use]
    pub const fn version(&self) -> StreamVersion {
        self.version
    }
}

/// What to refund, and how much of it.
#[derive(Debug, Clone)]
pub struct RefundDraft {
    purchase: EntryId,
    values: RefundValues,
}

impl RefundDraft {
    pub(super) const fn purchase(&self) -> EntryId {
        self.purchase
    }

    pub(super) const fn values(&self) -> &RefundValues {
        &self.values
    }

    /// `values` of the card purchase `purchase`.
    #[must_use]
    pub const fn new(purchase: EntryId, values: RefundValues) -> Self {
        Self { purchase, values }
    }
}
