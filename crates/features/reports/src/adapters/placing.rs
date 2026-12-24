//! Putting what a purchase bills, and its refunds, on the statements.

use std::collections::BTreeMap;

use muninn_cards::events::{Billed, Credited, CycleHistory, Installment};
use muninn_core::calendar::CalendarDate;
use muninn_core::money::{Money, MoneyError};

use super::statements::Purchased;
use crate::domain::{Share, Sheet};

pub(super) type Sheets = BTreeMap<CalendarDate, Sheet>;

pub(super) fn sheet(sheets: &mut Sheets, closing: CalendarDate) -> &mut Sheet {
    sheets.entry(closing).or_insert_with(|| Sheet::new(closing))
}

fn bill(sheets: &mut Sheets, closing: CalendarDate, share: Share) {
    sheet(sheets, closing).buy(share);
}

/// What a payment divided over a statement sees of an installment: less the credits its
/// purchase has there.
fn left_of(billed: &Billed, closing: CalendarDate, amount: Money) -> Result<Money, MoneyError> {
    let credits = billed.credits().iter();
    let mut credits = credits.filter(|found| found.closing() == closing);
    credits.try_fold(amount, |left, found| left.checked_sub(found.credit()))
}

fn bill_some(sheets: &mut Sheets, closing: CalendarDate, share: Option<Share>) {
    let Some(share) = share else {
        return;
    };
    bill(sheets, closing, share);
}

/// Takes `credit` off the statement closing on `closing`.
pub(super) fn take_off(
    sheets: &mut Sheets,
    closing: CalendarDate,
    credit: Money,
) -> Result<(), MoneyError> {
    sheet(sheets, closing).owe(credit.checked_neg()?);
    Ok(())
}

/// The first statement with a refund.
pub(super) fn first_refunded(
    history: &CycleHistory,
    purchases: &[Purchased],
) -> Result<Option<CalendarDate>, MoneyError> {
    let billed = purchases
        .iter()
        .map(|found| found.billable().billed(history));
    let billed: Vec<Billed> = billed.collect::<Result<_, _>>()?;
    let credits = billed.iter().flat_map(Billed::credits);
    Ok(credits.map(Credited::closing).min())
}

/// A purchase and what it bills.
pub(super) struct Placing<'purchase> {
    found: &'purchase Purchased,
    billed: &'purchase Billed,
}

impl<'purchase> Placing<'purchase> {
    pub(super) const fn new(found: &'purchase Purchased, billed: &'purchase Billed) -> Self {
        Self { found, billed }
    }

    pub(super) fn installment(
        &self,
        sheets: &mut Sheets,
        part: Installment,
    ) -> Result<(), MoneyError> {
        sheet(sheets, part.closing()).owe(part.amount());
        let left = left_of(self.billed, part.closing(), part.amount())?;
        let some = (left.minor_units() > 0).then(|| self.found.share(left));
        bill_some(sheets, part.closing(), some);
        Ok(())
    }
}
