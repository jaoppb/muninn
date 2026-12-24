//! A card's statements, from what its events said. Both adapters build them through this, by the
//! rules of the `cards` slice.

use std::collections::BTreeMap;

use muninn_cards::events::{
    Balance, Bought, CycleChange, CycleHistory, Ledger, LedgerError, LedgerEvent, Payment,
    Statement, StatementStatus,
};
use muninn_core::calendar::CalendarDate;
use muninn_core::money::{Money, MoneyError};

use crate::domain::{
    Card, CardStatements, Carried, Dates, Line, Owed, Paid, Share, Sheet, StatementDue, Status,
    TagId, total,
};

/// A purchase on a card, on any date: its tags and its billed installments.
#[derive(Debug, Clone)]
pub(super) struct Purchased {
    date: CalendarDate,
    tags: Vec<TagId>,
    parts: Vec<Money>,
}

impl Purchased {
    pub(super) const fn new(date: CalendarDate, tags: Vec<TagId>, parts: Vec<Money>) -> Self {
        Self { date, tags, parts }
    }

    /// `part` of it, with its tags.
    fn share(&self, part: Money) -> Share {
        Share::new(self.tags.clone(), part)
    }
}

/// What the events of one card left.
#[derive(Debug)]
pub(super) struct Recorded {
    cycles: Vec<CycleChange>,
    events: Vec<LedgerEvent>,
    purchases: Vec<Purchased>,
}

impl Recorded {
    pub(super) const fn new(
        cycles: Vec<CycleChange>,
        events: Vec<LedgerEvent>,
        purchases: Vec<Purchased>,
    ) -> Self {
        Self {
            cycles,
            events,
            purchases,
        }
    }
}

/// Why the statements of a card cannot be built.
#[derive(Debug, thiserror::Error)]
pub(super) enum Unreadable {
    #[error(transparent)]
    Money(#[from] MoneyError),
    #[error(transparent)]
    Ledger(#[from] LedgerError),
    #[error("a statement has no due date")]
    NoDueDate,
}

/// The ledger and days of a card, on a day.
struct Told<'card> {
    card: &'card Card,
    history: CycleHistory,
    ledger: Ledger,
    today: CalendarDate,
}

type Sheets = BTreeMap<CalendarDate, Sheet>;

fn sheet(sheets: &mut Sheets, closing: CalendarDate) -> &mut Sheet {
    sheets.entry(closing).or_insert_with(|| Sheet::new(closing))
}

fn bill(sheets: &mut Sheets, closing: CalendarDate, share: Share) {
    sheet(sheets, closing).buy(share);
}

fn carried_of(payment: &Payment) -> Result<Option<Carried>, MoneyError> {
    let carry = payment.settlement().carry();
    carry
        .map(|carry| Ok(Carried::new(carry.covered(), carry.interest()?)))
        .transpose()
}

impl Told<'_> {
    fn buy(&self, sheets: &mut Sheets, purchases: &[Purchased]) {
        let each = purchases.iter();
        each.for_each(|found| self.place(sheets, found));
    }

    /// Puts one installment on each statement from the purchase's on.
    fn place(&self, sheets: &mut Sheets, found: &Purchased) {
        let closings = self.history.closings_after(found.date);
        let billed = found.parts.iter().zip(closings);
        billed.for_each(|(part, closing)| bill(sheets, closing, found.share(*part)));
    }

    fn settle(&self, sheets: &mut Sheets, payment: &Payment) -> Result<(), MoneyError> {
        let carried = carried_of(payment)?;
        let settlement = payment.settlement();
        let paid = Paid::new(payment.funding().date(), settlement.amount(), carried);
        sheet(sheets, payment.closing()).pay(paid);
        let next = self.history.closing_after(payment.closing());
        let line = carried.map(|carried| Line::new(payment.closing(), carried));
        let _ = next
            .zip(line)
            .map(|(next, line)| sheet(sheets, next).carry(line));
        Ok(())
    }

    fn status(&self, balance: Balance, closing: CalendarDate) -> Status {
        match balance.status(Statement::as_of(closing, self.today).state()) {
            StatementStatus::Open => Status::Open,
            StatementStatus::Closed => Status::Closed,
            StatementStatus::PartlyPaid => Status::PartlyPaid,
            StatementStatus::Paid => Status::Paid,
        }
    }

    fn balance(&self, sheet: &Sheet) -> Result<Balance, Unreadable> {
        let purchases: Money = total(self.card.currency(), sheet.bought())?;
        let bought = Bought::new(sheet.closing(), purchases);
        Ok(self.ledger.balance(bought, &self.history)?)
    }

    fn due(&self, sheet: &Sheet) -> Result<Option<StatementDue>, Unreadable> {
        let balance = self.balance(sheet)?;
        let owing = balance.total().minor_units() > 0;
        owing.then(|| self.falling(sheet, balance)).transpose()
    }

    fn falling(&self, sheet: &Sheet, balance: Balance) -> Result<StatementDue, Unreadable> {
        let closing = sheet.closing();
        let set = self.ledger.due_override(closing);
        let due = set.or_else(|| self.history.due_after(closing));
        let dates = Dates::new(closing, due.ok_or(Unreadable::NoDueDate)?);
        let owed = Owed::new(balance.total(), balance.outstanding());
        Ok(StatementDue::new(
            dates,
            owed,
            self.status(balance, closing),
        ))
    }
}

fn folded(events: &[LedgerEvent]) -> Result<Ledger, LedgerError> {
    events.iter().try_fold(Ledger::default(), Ledger::after)
}

fn built(told: &Told<'_>, purchases: &[Purchased]) -> Result<Sheets, Unreadable> {
    let mut sheets = Sheets::new();
    told.buy(&mut sheets, purchases);
    for payment in told.ledger.active() {
        told.settle(&mut sheets, payment)?;
    }
    Ok(sheets)
}

/// The statements of `card` from what was `recorded`, as of `today`.
pub(super) fn of_card(
    card: Card,
    recorded: Recorded,
    today: CalendarDate,
) -> Result<CardStatements, Unreadable> {
    let told = Told {
        card: &card,
        history: CycleHistory::new(recorded.cycles),
        ledger: folded(&recorded.events)?,
        today,
    };
    let sheets = built(&told, &recorded.purchases)?;
    let dues = sheets.values().map(|sheet| told.due(sheet));
    let dues = dues.collect::<Result<Vec<_>, _>>()?;
    let dues = dues.into_iter().flatten().collect();
    let sheets = sheets.into_values().collect();
    Ok(CardStatements::new(card, sheets, dues))
}
