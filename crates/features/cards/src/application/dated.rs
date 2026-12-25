//! The statements of a sheet as of a day.

use std::collections::{BTreeMap, BTreeSet};

use muninn_core::calendar::{CalendarDate, Month};
use muninn_core::money::Money;

use super::neighbouring::Placed;
use super::sheet::{Sheet, failed};
use super::statement_view::{Bills, Received};
use super::{
    CardRefusal, Neighbouring, PortError, StatementDates, StatementLines, StatementSummary,
    StatementView,
};
use crate::domain::{Bought, Installment, Statement};

/// The sums of the statements of a sheet, as of a day.
pub(super) struct Dated<'sheet> {
    sheet: &'sheet Sheet,
    today: CalendarDate,
    credits: CreditsIn,
}

/// The credit each statement receives.
struct CreditsIn(BTreeMap<CalendarDate, Money>);

impl<'sheet> Dated<'sheet> {
    pub(super) const fn new(
        sheet: &'sheet Sheet,
        today: CalendarDate,
        credits: BTreeMap<CalendarDate, Money>,
    ) -> Self {
        Self {
            sheet,
            today,
            credits: CreditsIn(credits),
        }
    }
}

impl Dated<'_> {
    fn credit(&self, closing: CalendarDate) -> Money {
        let found = self.credits.0.get(&closing).copied();
        found.unwrap_or_else(|| self.sheet.zero())
    }

    fn due(&self, closing: CalendarDate) -> Result<CalendarDate, CardRefusal> {
        let set = self.sheet.stream().ledger().due_override(closing);
        let due = set.or_else(|| self.sheet.history().due_after(closing));
        Ok(due.ok_or_else(|| PortError::Failed("no due date".into()))?)
    }

    fn month(&self, closing: Option<CalendarDate>) -> Result<Month, CardRefusal> {
        let history = self.sheet.history();
        let month = closing.and_then(|closing| history.month_of(closing));
        Ok(month.ok_or_else(|| PortError::Failed("no statement month".into()))?)
    }

    fn opening(&self, closing: CalendarDate) -> Result<CalendarDate, CardRefusal> {
        let opening = self.sheet.history().opening_of(closing);
        Ok(opening.ok_or_else(|| PortError::Failed("no first day".into()))?)
    }

    fn neighbours(&self, closing: CalendarDate) -> Result<Neighbouring, CardRefusal> {
        let history = self.sheet.history();
        let previous = self.month(history.opening_of(closing))?;
        let next = self.month(history.closing_after(closing))?;
        Ok(Neighbouring::new(previous, next))
    }

    /// The summary of the statement closing on `closing`.
    pub(super) fn summary(&self, closing: CalendarDate) -> Result<StatementSummary, CardRefusal> {
        let net = self.sheet.net(closing).map_err(failed)?;
        let bought = net.checked_sub(self.credit(closing)).map_err(failed)?;
        let ledger = self.sheet.stream().ledger();
        let balance = ledger.balance(Bought::new(closing, bought), self.sheet.history())?;
        let due = self.due(closing)?;
        let dates = StatementDates::new(closing, due, self.month(Some(closing))?);
        let dates = dates.opening_on(self.opening(closing)?);
        let status = balance.status(Statement::as_of(closing, self.today).state());
        Ok(StatementSummary::new(dates, status, balance))
    }

    fn lines(&self, closing: CalendarDate) -> Result<StatementLines, CardRefusal> {
        let ledger = self.sheet.stream().ledger();
        let payments = ledger.active().filter(|found| found.closing() == closing);
        let purchases = self.sheet.lined();
        let bought = purchases
            .clone()
            .filter_map(|found| found.installment_on(closing));
        let refunds = purchases.flat_map(|found| found.refunds_on(closing));
        let line = self.sheet.carried_line(closing).map_err(failed)?;
        Ok(StatementLines::new(
            Bills::new(bought.collect(), refunds.collect()),
            Received::new(line, self.credit(closing)),
            payments.copied().collect(),
        ))
    }

    /// The statement closing on `closing`. There is none when no statement of the card closes
    /// that day.
    pub(super) fn statement(&self, closing: CalendarDate) -> Result<StatementView, CardRefusal> {
        let exists = self.sheet.history().closes_on(closing);
        exists.then_some(()).ok_or(CardRefusal::Unknown)?;
        let placed = Placed::new(self.neighbours(closing)?, self.sheet.stream().shown());
        Ok(StatementView::new(
            self.summary(closing)?,
            self.lines(closing)?,
            placed,
        ))
    }

    /// The closing dates to list: with a purchase, a refund, a payment, a carried line or credit,
    /// and the open one. Newest first.
    pub(super) fn closings(&self) -> Vec<CalendarDate> {
        let billed = self.sheet.lined();
        let installments = billed.flat_map(|found| found.billed().installments());
        let bought = installments.map(Installment::closing);
        let open = self.sheet.history().closing_after(self.today);
        let refunded = self.sheet.credits().chain(self.credits.0.keys().copied());
        let settled = self.sheet.stream().ledger().closings(self.sheet.history());
        let every = bought.chain(open).chain(refunded).chain(settled);
        let every: BTreeSet<CalendarDate> = every.collect();
        every.into_iter().rev().collect()
    }
}
