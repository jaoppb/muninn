//! The card purchases of the in-memory expenses.

use std::cmp::Ordering;

use muninn_core::money::Money;

use super::memory_entries::MemoryExpenses;
use crate::application::{CardCharge, CardCharges, CardQuery, PortError, RefundRepository as _};
use crate::domain::{EntryProfile, EntryState, ExpenseKind};

async fn charges_of(
    entries: &MemoryExpenses,
    purchases: Vec<EntryProfile<ExpenseKind>>,
) -> Result<Vec<CardCharge>, PortError> {
    let mut charges = Vec::new();
    for purchase in purchases {
        let stream = entries.refunds(purchase.key()).await?;
        let counting = stream.refunds().active().cloned().collect();
        charges.push(CardCharge::new(purchase, counting));
    }
    Ok(charges)
}

impl CardCharges for MemoryExpenses {
    async fn purchases(&self, query: CardQuery) -> Result<Vec<CardCharge>, PortError> {
        let mut found = self.all(query.owner()).await?;
        found.retain(|profile| charge(profile, query).is_some());
        found.sort_by(newest_first);
        charges_of(self, found).await
    }

    async fn charged(&self, query: CardQuery) -> Result<Money, PortError> {
        let found = self.purchases(query).await?;
        let mut amounts = found.iter().filter_map(|held| net(held, query));
        let sum = amounts.try_fold(0_i64, i64::checked_add);
        let sum = sum.ok_or_else(|| PortError::Failed("the sum is out of range".into()))?;
        Ok(Money::new(sum, query.currency()))
    }
}

fn net(held: &CardCharge, query: CardQuery) -> Option<i64> {
    let charged = charge(held.purchase(), query)?;
    let mut refunds = held.refunds().iter();
    refunds.try_fold(charged, |left, refund| {
        let amount = refund.registration().details().amount().money();
        left.checked_sub(amount.minor_units())
    })
}

/// The order of a statement: the latest date first, then the latest id.
fn newest_first(one: &EntryProfile<ExpenseKind>, other: &EntryProfile<ExpenseKind>) -> Ordering {
    let date = |found: &EntryProfile<ExpenseKind>| found.entry().details().posting().date();
    let later = date(other).cmp(&date(one));
    later.then_with(|| other.key().entry_id().cmp(&one.key().entry_id()))
}

/// What `profile` adds to the sum of `query`.
fn charge(profile: &EntryProfile<ExpenseKind>, query: CardQuery) -> Option<i64> {
    let entry = profile.entry();
    let posting = entry.details().posting();
    let money = posting.amount().money();
    let counts = entry.state() == EntryState::Active
        && posting.paid_from().card() == Some(query.card())
        && money.currency() == query.currency();
    counts.then(|| money.minor_units())
}
