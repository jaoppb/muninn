//! The credit a statement that closes below zero, or paid for more than it adds up to, leaves
//! to the next one.

use std::collections::BTreeMap;

use muninn_core::calendar::CalendarDate;
use muninn_core::money::{Money, MoneyError};

use super::CycleHistory;

/// Where the credit of statements starts and until when statements have closed.
#[derive(Debug, Clone, Copy)]
pub struct CreditSpan<'history> {
    history: &'history CycleHistory,
    first: Option<CalendarDate>,
    today: CalendarDate,
}

impl<'history> CreditSpan<'history> {
    /// The statements from the one closing on `first`, the earliest with a refund or a payment, as of
    /// `today`.
    #[must_use]
    pub const fn new(
        history: &'history CycleHistory,
        first: Option<CalendarDate>,
        today: CalendarDate,
    ) -> Self {
        Self {
            history,
            first,
            today,
        }
    }

    /// The credit each statement receives from the one before: what a closed statement is left
    /// below zero, `net` being what a statement adds up to without it, less what was paid on it.
    /// Nothing is stored.
    ///
    /// # Errors
    ///
    /// [`MoneyError`] when a sum is out of range.
    pub fn carried(
        self,
        net: impl Fn(CalendarDate) -> Result<Money, MoneyError>,
    ) -> Result<BTreeMap<CalendarDate, Money>, MoneyError> {
        let history = self.history;
        let following = |closing: &CalendarDate| history.closing_after(*closing);
        let every = std::iter::successors(self.first, following);
        let mut closed = every.take_while(|closing| *closing <= self.today);
        let mut passing = Passing {
            history,
            received: Received(BTreeMap::new()),
        };
        closed.try_for_each(|closing| passing.pass_on(closing, net(closing)?))?;
        Ok(passing.received.0)
    }
}

/// The credit handed from each closed statement to the next.
struct Passing<'history> {
    history: &'history CycleHistory,
    received: Received,
}

struct Received(BTreeMap<CalendarDate, Money>);

impl Passing<'_> {
    /// Passes what the closed statement `current`, adding up to `net` before any credit, is
    /// below zero on to the next one.
    fn pass_on(&mut self, current: CalendarDate, net: Money) -> Result<(), MoneyError> {
        let credit = self.received.0.get(&current).copied();
        let total = credit.map_or(Ok(net), |credit| net.checked_sub(credit))?;
        let after = self.history.closing_after(current);
        let after = after.filter(|_| total.minor_units() < 0);
        let carried = after.map(|after| total.checked_neg().map(|credit| (after, credit)));
        self.received.0.extend(carried.transpose()?);
        Ok(())
    }
}
