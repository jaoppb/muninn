//! What a payment, a void and a due date change must satisfy.

use muninn_core::calendar::CalendarDate;
use muninn_core::money::Money;

use super::{
    Carry, DueDate, Funding, Ledger, LedgerError, LedgerEvent, Payment, PaymentId, PaymentKey,
    Settlement,
};
/// The money the person asks to pay and, when not all, to carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Asked {
    amount: Money,
    carry: Option<Money>,
}

impl Asked {
    /// `amount` now and `carry` on the next statement.
    #[must_use]
    pub const fn new(amount: Money, carry: Option<Money>) -> Self {
        Self { amount, carry }
    }

    /// The amount.
    #[must_use]
    pub const fn amount(&self) -> Money {
        self.amount
    }

    /// The line to carry.
    #[must_use]
    pub const fn carry(&self) -> Option<Money> {
        self.carry
    }
}

/// A payment the person asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Proposal {
    key: PaymentKey,
    funding: Funding,
    asked: Asked,
}

impl Proposal {
    /// The payment `key`, funded so.
    #[must_use]
    pub const fn new(key: PaymentKey, funding: Funding, asked: Asked) -> Self {
        Self {
            key,
            funding,
            asked,
        }
    }

    /// The statement it pays.
    #[must_use]
    pub const fn closing(&self) -> CalendarDate {
        self.key.closing()
    }

    /// The id it takes.
    #[must_use]
    pub const fn payment_id(&self) -> PaymentId {
        self.key.payment_id()
    }

    /// Where the money comes from.
    #[must_use]
    pub const fn funding(&self) -> Funding {
        self.funding
    }

    /// The money.
    #[must_use]
    pub const fn asked(&self) -> Asked {
        self.asked
    }
}

/// The days that rule when a statement is paid: its first one, today and the closing date of
/// the statement open today.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Period {
    opened: CalendarDate,
    today: CalendarDate,
    current: CalendarDate,
}

impl Period {
    /// A statement that opened on `opened`, seen on `today`, when `current` is the open one.
    #[must_use]
    pub const fn new(opened: CalendarDate, today: CalendarDate, current: CalendarDate) -> Self {
        Self {
            opened,
            today,
            current,
        }
    }

    /// Whether the statement closing on `closing` takes payments: closed, or the open one.
    fn takes(self, closing: CalendarDate) -> Result<(), LedgerError> {
        let takes = self.today >= closing || closing == self.current;
        takes.then_some(()).ok_or(LedgerError::StatementOpen)
    }

    /// A payment before the closing date is dated from the statement's first day up to today;
    /// one from the closing date on needs the statement closed.
    fn dates(self, closing: CalendarDate, date: CalendarDate) -> Result<(), LedgerError> {
        let early = date < closing && date >= self.opened && date <= self.today;
        let late = date >= closing && self.today >= closing;
        (early || late)
            .then_some(())
            .ok_or(LedgerError::OutsideStatement)
    }
}

/// What a statement owes, and when.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Owed {
    outstanding: Money,
    period: Period,
}

impl Owed {
    /// `outstanding` on a statement in `period`.
    #[must_use]
    pub const fn new(outstanding: Money, period: Period) -> Self {
        Self {
            outstanding,
            period,
        }
    }
}

fn carried(asked: Asked, outstanding: Money) -> Result<Option<Carry>, LedgerError> {
    let Some(line) = asked.carry else {
        return Ok(None);
    };
    let rest = outstanding.checked_sub(asked.amount);
    let rest = rest.map_err(|_| LedgerError::Amounts)?;
    if rest.minor_units() <= 0 {
        return Err(LedgerError::NothingToCarry);
    }
    if line.minor_units() < rest.minor_units() {
        return Err(LedgerError::CarryBelowRemainder);
    }
    Ok(Some(Carry::new(rest, line)))
}

fn settlement(asked: Asked, owed: Owed) -> Result<Settlement, LedgerError> {
    if asked.amount.minor_units() <= 0 {
        return Err(LedgerError::NotPositive);
    }
    if asked.amount.minor_units() > owed.outstanding.minor_units() {
        return Err(LedgerError::ExceedsOutstanding);
    }
    let carry = carried(asked, owed.outstanding)?;
    Ok(Settlement::new(asked.amount, carry))
}

impl Ledger {
    /// The event that records the payment.
    ///
    /// # Errors
    ///
    /// [`LedgerError`] when a rule refuses it.
    pub fn pay(&self, proposal: &Proposal, owed: Owed) -> Result<LedgerEvent, LedgerError> {
        let new = !self.holds(proposal.payment_id());
        new.then_some(()).ok_or(LedgerError::DuplicatePayment)?;
        let (closing, date) = (proposal.closing(), proposal.funding.date());
        owed.period.takes(closing)?;
        owed.period.dates(closing, date)?;
        let carries = date < closing && proposal.asked.carry.is_some();
        (!carries)
            .then_some(())
            .ok_or(LedgerError::CarryBeforeClosing)?;
        let settled = settlement(proposal.asked, owed)?;
        let payment = Payment::new(proposal.key, proposal.funding, settled);
        Ok(LedgerEvent::PaymentRecorded(payment))
    }

    /// The event that voids the payment; `next` is the closing date after its statement's.
    ///
    /// # Errors
    ///
    /// When it does not count, or it carried a line to a statement that has a payment.
    pub fn void(
        &self,
        payment_id: PaymentId,
        next: Option<CalendarDate>,
    ) -> Result<LedgerEvent, LedgerError> {
        let payment = self.counting(payment_id)?;
        let carries = payment.settlement().carry().is_some();
        let next_paid = self.active().any(|found| Some(found.closing()) == next);
        let free = !(carries && next_paid);
        free.then_some(()).ok_or(LedgerError::NextStatementPaid)?;
        Ok(LedgerEvent::PaymentVoided(payment_id))
    }

    /// The event that sets the due date, or `None` when it is this already.
    ///
    /// # Errors
    ///
    /// [`LedgerError::DueBeforeClosing`].
    pub fn change_due(&self, change: DueDate) -> Result<Option<LedgerEvent>, LedgerError> {
        let after = change.due() >= change.closing();
        after.then_some(()).ok_or(LedgerError::DueBeforeClosing)?;
        let changed = self.due_override(change.closing()) != Some(change.due());
        Ok(changed.then_some(LedgerEvent::DueDateChanged(change)))
    }
}
