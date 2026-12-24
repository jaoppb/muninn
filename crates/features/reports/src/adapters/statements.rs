//! A card's statements, from what its events said. Both adapters build them through this, by the
//! rules of the `cards` slice.

use std::collections::BTreeMap;

use muninn_cards::events::{
    Balance, Billable, Billed, Bought, CreditSpan, CycleChange, CycleHistory, Ledger, LedgerError,
    LedgerEvent, Payment, Statement, StatementStatus,
};
use muninn_core::calendar::CalendarDate;
use muninn_core::money::{Money, MoneyError};

use crate::domain::{
    Card, CardStatements, Carried, Dates, Line, Owed, Paid, Share, Sheet, StatementDue, Status,
    TagId,
};

/// A purchase on a card, on any date: its tags and what it bills.
#[derive(Debug, Clone)]
pub(super) struct Purchased {
    tags: Vec<TagId>,
    billable: Billable,
}

impl Purchased {
    pub(super) const fn new(tags: Vec<TagId>, billable: Billable) -> Self {
        Self { tags, billable }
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

/// What a payment divided over a statement sees of an installment: less the credits its
/// purchase has there.
fn left_of(billed: &Billed, closing: CalendarDate, amount: Money) -> Result<Money, MoneyError> {
    let credits = billed.credits().iter();
    let mut credits = credits.filter(|found| found.closing() == closing);
    credits.try_fold(amount, |left, found| left.checked_sub(found.credit()))
}

impl Told<'_> {
    fn buy(&self, sheets: &mut Sheets, purchases: &[Purchased]) -> Result<(), MoneyError> {
        let mut each = purchases.iter();
        each.try_for_each(|found| self.place(sheets, found))
    }

    /// Puts its installments and the credits of its refunds on their statements.
    fn place(&self, sheets: &mut Sheets, found: &Purchased) -> Result<(), MoneyError> {
        let billed = found.billable.billed(&self.history)?;
        for part in billed.installments() {
            sheet(sheets, part.closing()).owe(part.amount());
            let left = left_of(&billed, part.closing(), part.amount())?;
            if left.minor_units() > 0 {
                bill(sheets, part.closing(), found.share(left));
            }
        }
        for credit in billed.credits() {
            sheet(sheets, credit.closing()).owe(credit.credit().checked_neg()?);
        }
        Ok(())
    }

    /// Takes off each statement the credit the one before left over.
    fn credit(&self, sheets: &mut Sheets, purchases: &[Purchased]) -> Result<(), Unreadable> {
        let mut first = None;
        for found in purchases {
            let billed = found.billable.billed(&self.history)?;
            let closings = billed.credits().iter().map(|credit| credit.closing());
            first = closings.chain(first).min();
        }
        let span = CreditSpan::new(&self.history, first, self.today);
        let received = span.carried(|closing| self.net(sheets, closing))?;
        for (closing, credit) in received {
            sheet(sheets, closing).owe(credit.checked_neg()?);
        }
        Ok(())
    }

    /// What a statement adds up to: what is owed on it and the line carried into it.
    fn net(&self, sheets: &Sheets, closing: CalendarDate) -> Result<Money, MoneyError> {
        let owed = sheets.get(&closing).map(Sheet::owed).unwrap_or_default();
        let lines = self.ledger.carried_into(closing, &self.history);
        let zero = Money::new(0, self.card.currency());
        let mut every = owed.iter().copied().chain(lines);
        every.try_fold(zero, Money::checked_add)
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
        let zero = Money::new(0, self.card.currency());
        let mut owed = sheet.owed().iter().copied();
        let purchases = owed.try_fold(zero, Money::checked_add)?;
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
    told.buy(&mut sheets, purchases)?;
    told.credit(&mut sheets, purchases)?;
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
