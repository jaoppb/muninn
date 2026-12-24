//! The ledger of one card: one stream, so that two payments cannot both pay the same rest.

use std::collections::BTreeMap;

use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::Aggregate;

use super::{Payment, PaymentId};
use crate::domain::CreditCardId;

/// The due date the person set for one statement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DueDate {
    closing: CalendarDate,
    due: CalendarDate,
}

impl DueDate {
    /// The statement closing on `closing` is due on `due`.
    #[must_use]
    pub const fn new(closing: CalendarDate, due: CalendarDate) -> Self {
        Self { closing, due }
    }

    /// Which statement.
    #[must_use]
    pub const fn closing(&self) -> CalendarDate {
        self.closing
    }

    /// When it is due.
    #[must_use]
    pub const fn due(&self) -> CalendarDate {
        self.due
    }
}

/// What happened on a card's statements.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LedgerEvent {
    /// A statement was paid, in full or in part.
    PaymentRecorded(Payment),
    /// A payment was undone, for good.
    PaymentVoided(PaymentId),
    /// The person set the due date of one statement.
    DueDateChanged(DueDate),
}

/// A refused change, or a history that cannot be folded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum LedgerError {
    /// The statement has not closed and is not the one open today.
    #[error("the statement is not the open one")]
    StatementOpen,
    /// The payment is dated outside what the statement takes.
    #[error("the payment is dated outside the statement")]
    OutsideStatement,
    /// A carried line asked by a payment dated before the closing date.
    #[error("a payment before the closing date carries nothing")]
    CarryBeforeClosing,
    /// Zero or below.
    #[error("the amount is not above zero")]
    NotPositive,
    /// More than is owed.
    #[error("the amount is more than what is outstanding")]
    ExceedsOutstanding,
    /// A carried line below the rest it replaces.
    #[error("the carried amount is below the rest")]
    CarryBelowRemainder,
    /// A carried line with nothing left to carry.
    #[error("nothing is left to carry")]
    NothingToCarry,
    /// The id is used.
    #[error("a payment with this id exists")]
    DuplicatePayment,
    /// No payment with this id on this statement.
    #[error("there is no such payment")]
    UnknownPayment,
    /// The payment is voided already.
    #[error("the payment is voided")]
    Voided,
    /// The next statement, which holds the carried line, has a payment.
    #[error("the next statement has a payment")]
    NextStatementPaid,
    /// A due date before the closing date.
    #[error("the due date is before the closing date")]
    DueBeforeClosing,
    /// A sum that does not fit, or of two currencies.
    #[error("the amounts cannot be summed")]
    Amounts,
}

/// Whether a recorded payment counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PaymentState {
    Active,
    Voided,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Recorded {
    payment: Payment,
    state: PaymentState,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Records(Vec<Recorded>);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct DueDates(BTreeMap<CalendarDate, CalendarDate>);

/// The payments and due dates of one card, in the order they happened.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ledger {
    payments: Records,
    due_dates: DueDates,
}

impl Ledger {
    /// The payments that count, oldest first.
    pub fn active(&self) -> impl Iterator<Item = &Payment> {
        let counting = self.payments.0.iter();
        let counting = counting.filter(|found| found.state == PaymentState::Active);
        counting.map(|found| &found.payment)
    }

    /// Whether any payment, voided or not, has this id.
    #[must_use]
    pub fn holds(&self, payment_id: PaymentId) -> bool {
        let mut every = self.payments.0.iter();
        every.any(|found| found.payment.payment_id() == payment_id)
    }

    /// The due date set for the statement closing on `closing`.
    #[must_use]
    pub fn due_override(&self, closing: CalendarDate) -> Option<CalendarDate> {
        self.due_dates.0.get(&closing).copied()
    }

    /// The payment `payment_id`, if it still counts.
    ///
    /// # Errors
    ///
    /// [`LedgerError::UnknownPayment`] and [`LedgerError::Voided`].
    pub fn counting(&self, payment_id: PaymentId) -> Result<&Payment, LedgerError> {
        let mut every = self.payments.0.iter();
        let found = every.find(|found| found.payment.payment_id() == payment_id);
        let found = found.ok_or(LedgerError::UnknownPayment)?;
        match found.state {
            PaymentState::Active => Ok(&found.payment),
            PaymentState::Voided => Err(LedgerError::Voided),
        }
    }

    fn record(&mut self, payment: Payment) -> Result<(), LedgerError> {
        let new = !self.holds(payment.payment_id());
        new.then_some(()).ok_or(LedgerError::DuplicatePayment)?;
        let state = PaymentState::Active;
        self.payments.0.push(Recorded { payment, state });
        Ok(())
    }

    fn undo(&mut self, payment_id: PaymentId) -> Result<(), LedgerError> {
        self.counting(payment_id)?;
        let mut every = self.payments.0.iter_mut();
        let found = every.find(|found| found.payment.payment_id() == payment_id);
        let found = found.ok_or(LedgerError::UnknownPayment)?;
        found.state = PaymentState::Voided;
        Ok(())
    }

    fn set_due(&mut self, change: DueDate) {
        self.due_dates.0.insert(change.closing(), change.due());
    }

    /// This ledger after `event`.
    ///
    /// # Errors
    ///
    /// [`LedgerError`] when `event` cannot follow.
    pub fn after(mut self, event: &LedgerEvent) -> Result<Self, LedgerError> {
        match event {
            LedgerEvent::PaymentRecorded(payment) => self.record(*payment)?,
            LedgerEvent::PaymentVoided(payment_id) => self.undo(*payment_id)?,
            LedgerEvent::DueDateChanged(change) => self.set_due(*change),
        }
        Ok(self)
    }
}

impl Aggregate for Ledger {
    type Identity = CreditCardId;
    type Event = LedgerEvent;
    type Error = LedgerError;

    const STREAM_TYPE: &'static str = "cards.statements";

    fn apply(state: Option<Self>, event: &LedgerEvent) -> Result<Self, LedgerError> {
        state.unwrap_or_default().after(event)
    }
}
