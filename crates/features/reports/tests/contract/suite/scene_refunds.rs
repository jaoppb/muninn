//! The purchases of a scene that are refunded, and their refunds.

use muninn_core::Uuid;
use muninn_core::ids::UserId;
use muninn_core::money::{InstallmentCount, InstallmentPlan, InstallmentRefund};
use muninn_entries::events::{
    Amount, CardId, EntryDetails, EntryEvent, EntryId, ExpenseKind, RefundCodec, RefundDetails,
    RefundEvent, RefundId, RefundTerms, Refunds, Registration,
};
use muninn_reports::adapters::memory::Stream;
use muninn_shared::store::Store;

use super::scene::{Scene, detail};
use super::support::{Outcome, World, append, money, new_id};

async fn returned(store: &Store, told: (UserId, EntryId, RefundEvent)) -> Outcome<()> {
    append::<Refunds>(store, RefundCodec, told).await
}

pub(super) fn refunded(
    (minor_units, date): (i64, &str),
    rule: InstallmentRefund,
) -> Outcome<RefundDetails> {
    let amount = Amount::new(money(minor_units, "BRL")?)?;
    Ok(RefundDetails::new(
        amount,
        date.parse()?,
        RefundTerms::new(rule, None),
    ))
}

impl Scene {
    /// A purchase on the card, to refund later.
    pub(super) async fn bought(
        &self,
        (minor_units, date, count): (i64, &str, u16),
        tags: &[Uuid],
    ) -> Outcome<(Uuid, EntryDetails<ExpenseKind>)> {
        let spent = (minor_units, date);
        let count = InstallmentCount::new(count).ok_or("installments")?;
        let found = detail(spent, CardId::from(self.card), tags)?;
        let posting = found
            .posting()
            .in_installments(InstallmentPlan::over(count));
        let details = EntryDetails::new(posting, found.description().clone());
        let entry = new_id();
        let event = EntryEvent::Registered(details.clone());
        self.told(EntryId::from(entry), event).await?;
        Ok((entry, details))
    }

    pub(super) async fn amends(
        &self,
        entry: Uuid,
        details: EntryDetails<ExpenseKind>,
    ) -> Outcome<()> {
        self.told(EntryId::from(entry), EntryEvent::Amended(details))
            .await
    }

    pub(super) async fn refunds(&self, entry: Uuid, event: RefundEvent) -> Outcome<()> {
        let key = EntryId::from(entry);
        match &self.person.world {
            World::Memory(months) => months.refund(Stream::new(self.person.owner, key), &event),
            World::Sqlite(store) => returned(store, (self.person.owner, key, event)).await?,
        }
        Ok(())
    }

    /// Refunds `entry` with `(amount, date)`, by `rule`, and answers the refund's id.
    pub(super) async fn refund(
        &self,
        entry: Uuid,
        (minor_units, date, rule): (i64, &str, InstallmentRefund),
    ) -> Outcome<RefundId> {
        let refund = RefundId::from(new_id());
        let details = refunded((minor_units, date), rule)?;
        let registration = Registration::new(refund, CardId::from(self.card), details);
        self.refunds(entry, RefundEvent::Registered(registration))
            .await?;
        Ok(refund)
    }
}
