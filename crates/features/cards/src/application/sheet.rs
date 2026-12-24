//! Everything a card's statements are computed from, read once.

use std::collections::{BTreeMap, BTreeSet};

use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::StreamVersion;
use muninn_core::money::{Currency, Money, MoneyError};

use super::statement_purchase::Lined;
use super::{CardRefusal, LedgerStream, PortError, StatementPurchase, StatementRefund};
use crate::domain::{
    Balance, Bought, CardProfile, CreditSpan, CycleHistory, Payment, Purchase, Statement,
    StatementStatus,
};

/// When a statement closed or closes, and when it is due.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatementDates {
    closing: CalendarDate,
    due: CalendarDate,
}

impl StatementDates {
    /// The closing date, which names the statement.
    #[must_use]
    pub const fn closing(&self) -> CalendarDate {
        self.closing
    }

    /// The due date.
    #[must_use]
    pub const fn due(&self) -> CalendarDate {
        self.due
    }
}

/// A statement as the list shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatementSummary {
    dates: StatementDates,
    status: StatementStatus,
    balance: Balance,
}

impl StatementSummary {
    /// Its dates.
    #[must_use]
    pub const fn dates(&self) -> StatementDates {
        self.dates
    }

    /// Where it stands.
    #[must_use]
    pub const fn status(&self) -> StatementStatus {
        self.status
    }

    /// Its sums.
    #[must_use]
    pub const fn balance(&self) -> Balance {
        self.balance
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Payments(Vec<Payment>);

/// The installments and the refunds on a statement.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Bills {
    purchases: Vec<StatementPurchase>,
    refunds: Vec<StatementRefund>,
}

/// What a statement receives from before it: the carried line and the credit left over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Received {
    line: Money,
    credit: Money,
}

/// What a statement is made of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatementLines {
    bills: Bills,
    received: Received,
    payments: Payments,
}

impl StatementLines {
    /// The installments of purchases on it, the newest purchase first.
    #[must_use]
    pub fn purchases(&self) -> &[StatementPurchase] {
        &self.bills.purchases
    }

    /// The refunds on it, those of the newest purchase first.
    #[must_use]
    pub fn refunds(&self) -> &[StatementRefund] {
        &self.bills.refunds
    }

    /// The line carried from the statement before, zero without one.
    #[must_use]
    pub const fn carried(&self) -> Money {
        self.received.line
    }

    /// The credit left over from the statement before, zero or above.
    #[must_use]
    pub const fn carried_credit(&self) -> Money {
        self.received.credit
    }

    /// The payments of it that count, oldest first.
    #[must_use]
    pub fn payments(&self) -> &[Payment] {
        &self.payments.0
    }
}

/// One statement in full.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatementView {
    summary: StatementSummary,
    lines: StatementLines,
    version: StreamVersion,
}

impl StatementView {
    /// Its dates, status and sums.
    #[must_use]
    pub const fn summary(&self) -> StatementSummary {
        self.summary
    }

    /// Its lines.
    #[must_use]
    pub const fn lines(&self) -> &StatementLines {
        &self.lines
    }

    /// The version an action on it names.
    #[must_use]
    pub const fn version(&self) -> StreamVersion {
        self.version
    }
}

fn failed(error: MoneyError) -> CardRefusal {
    PortError::Failed(error.into()).into()
}

/// What was read of the card: its profile and days, its ledger and its purchases.
pub(super) struct Sheet {
    card: CardProfile,
    history: CycleHistory,
    stream: LedgerStream,
    purchases: Vec<Lined>,
}

/// The sums of the statements of a sheet, as of a day.
pub(super) struct Dated<'sheet> {
    sheet: &'sheet Sheet,
    today: CalendarDate,
    credits: BTreeMap<CalendarDate, Money>,
}

impl Sheet {
    pub(super) const fn new(
        card: CardProfile,
        history: CycleHistory,
        stream: LedgerStream,
    ) -> Self {
        Self {
            card,
            history,
            stream,
            purchases: Vec::new(),
        }
    }

    pub(super) fn with_purchases(mut self, purchases: Vec<Purchase>) -> Result<Self, CardRefusal> {
        let lined = purchases
            .into_iter()
            .map(|purchase| Lined::new(purchase, &self.history));
        self.purchases = lined.collect::<Result<_, _>>().map_err(failed)?;
        Ok(self)
    }

    pub(super) const fn card(&self) -> &CardProfile {
        &self.card
    }

    pub(super) const fn history(&self) -> &CycleHistory {
        &self.history
    }

    pub(super) const fn stream(&self) -> &LedgerStream {
        &self.stream
    }

    pub(super) const fn currency(&self) -> Currency {
        self.card.card().details().limit().money().currency()
    }

    const fn zero(&self) -> Money {
        Money::new(0, self.currency())
    }

    /// The installments on a statement less the credits of its refunds.
    fn net(&self, closing: CalendarDate) -> Result<Money, MoneyError> {
        let mut nets = self
            .purchases
            .iter()
            .map(|found| found.net(closing, self.zero()));
        nets.try_fold(self.zero(), |sum, net| sum.checked_add(net?))
    }

    fn carried_line(&self, closing: CalendarDate) -> Result<Money, MoneyError> {
        let ledger = self.stream.ledger();
        let mut lines = ledger.carried_into(closing, &self.history);
        lines.try_fold(self.zero(), Money::checked_add)
    }

    fn credits(&self) -> impl Iterator<Item = CalendarDate> {
        let billed = self.purchases.iter();
        let credits = billed.flat_map(|found| found.billed().credits());
        credits.map(|found| found.closing())
    }

    /// The sheet as of `today`, with the credit each statement receives.
    pub(super) fn as_of(&self, today: CalendarDate) -> Result<Dated<'_>, CardRefusal> {
        let span = CreditSpan::new(&self.history, self.credits().min(), today);
        let credits = span.carried(|closing| {
            let net = self.net(closing)?;
            net.checked_add(self.carried_line(closing)?)
        });
        Ok(Dated {
            sheet: self,
            today,
            credits: credits.map_err(failed)?,
        })
    }
}

impl Dated<'_> {
    fn credit(&self, closing: CalendarDate) -> Money {
        let found = self.credits.get(&closing).copied();
        found.unwrap_or_else(|| self.sheet.zero())
    }

    fn due(&self, closing: CalendarDate) -> Result<CalendarDate, CardRefusal> {
        let set = self.sheet.stream.ledger().due_override(closing);
        let due = set.or_else(|| self.sheet.history.due_after(closing));
        Ok(due.ok_or_else(|| PortError::Failed("no due date".into()))?)
    }

    /// The summary of the statement closing on `closing`.
    pub(super) fn summary(&self, closing: CalendarDate) -> Result<StatementSummary, CardRefusal> {
        let net = self.sheet.net(closing).map_err(failed)?;
        let bought = net.checked_sub(self.credit(closing)).map_err(failed)?;
        let ledger = self.sheet.stream.ledger();
        let balance = ledger.balance(Bought::new(closing, bought), &self.sheet.history)?;
        let due = self.due(closing)?;
        Ok(StatementSummary {
            dates: StatementDates { closing, due },
            status: balance.status(Statement::as_of(closing, self.today).state()),
            balance,
        })
    }

    fn lines(&self, closing: CalendarDate) -> Result<StatementLines, CardRefusal> {
        let ledger = self.sheet.stream.ledger();
        let payments = ledger.active().filter(|found| found.closing() == closing);
        let purchases = self.sheet.purchases.iter();
        Ok(StatementLines {
            bills: Bills {
                purchases: purchases.clone().filter_map(|found| found.on(closing)).collect(),
                refunds: purchases.flat_map(|found| found.refunds_on(closing)).collect(),
            },
            received: Received {
                line: self.sheet.carried_line(closing).map_err(failed)?,
                credit: self.credit(closing),
            },
            payments: Payments(payments.copied().collect()),
        })
    }

    /// The statement closing on `closing`. There is none when no statement of the card closes
    /// that day.
    pub(super) fn statement(&self, closing: CalendarDate) -> Result<StatementView, CardRefusal> {
        let exists = self.sheet.history.closes_on(closing);
        exists.then_some(()).ok_or(CardRefusal::Unknown)?;
        Ok(StatementView {
            summary: self.summary(closing)?,
            lines: self.lines(closing)?,
            version: self.sheet.stream.shown(),
        })
    }

    /// The closing dates to list: with a purchase, a refund, a payment, a carried line or credit,
    /// and the open one. Newest first.
    pub(super) fn closings(&self) -> Vec<CalendarDate> {
        let billed = self.sheet.purchases.iter();
        let installments = billed.flat_map(|found| found.billed().installments());
        let bought = installments.map(|found| found.closing());
        let open = self.sheet.history.closing_after(self.today);
        let refunded = self.sheet.credits().chain(self.credits.keys().copied());
        let settled = self.sheet.stream.ledger().closings(&self.sheet.history);
        let every = bought.chain(open).chain(refunded).chain(settled);
        let every: BTreeSet<CalendarDate> = every.collect();
        every.into_iter().rev().collect()
    }
}
