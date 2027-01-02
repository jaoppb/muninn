//! What is read, and refused, before a refund is written.

use muninn_core::calendar::CalendarDate;
use muninn_core::ids::UserId;
use muninn_core::ownership::owned_by;

use super::RefundBook;
use crate::application::entry::{CardPurchase, CardStandings, CardStatement, EntryRepository};
use crate::application::refund::bought::{Bought, Current};
use crate::application::refund::{
    Amendment, RefundKey, RefundProfile, RefundRefusal, RefundRepository, RefundValues, Today,
};
use crate::application::{PortError, WriteError};
use crate::domain::{EntryKey, EntryState, ExpenseKind, RefundDetails, RefundError};

impl<R, A, D> RefundBook<R, A, D>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    A: CardStandings,
    D: Today,
{
    /// The day that places a refund dated `date`: that day, or the person's today when it is
    /// later, so that a closed statement takes nothing.
    pub(super) async fn posted(
        &self,
        owner: UserId,
        date: CalendarDate,
    ) -> Result<CalendarDate, PortError> {
        Ok(date.max(self.calendar.days().today(owner).await?))
    }

    pub(super) async fn current(&self, key: RefundKey) -> Result<Current, RefundRefusal> {
        let purchase = self.entries.purchase_of(key.refund_id()).await?;
        let purchase = purchase.filter(|found| found.owner() == key.owner());
        let purchase = purchase.ok_or(RefundRefusal::Unknown)?;
        let stream = self.entries.refunds(purchase).await?;
        let refund = stream.refunds().find(key.refund_id()).cloned();
        let refund = refund.ok_or(RefundRefusal::Unknown)?;
        Ok(Current::new(purchase, stream, refund))
    }

    /// The refund, if it is at the version seen, counts and its statement is open. It carries the
    /// card's stream as the statement was read from it.
    pub(super) async fn changeable(&self, edit: Amendment) -> Result<Current, RefundRefusal> {
        let current = self.current(edit.request().key()).await?;
        let unchanged = current.stream().version() == Some(edit.seen());
        unchanged.then_some(()).ok_or(WriteError::Stale)?;
        let active = current.refund().state() == EntryState::Active;
        active.then_some(()).ok_or(RefundError::Voided)?;
        let registration = current.refund().registration();
        let posted = registration.details().posted();
        let owner = edit.request().key().owner();
        let asked = CardPurchase::new(owner, registration.card(), posted);
        let found = self.cards.statement(asked).await?;
        let closed = found.is_some_and(CardStatement::is_closed);
        let current = current.read_at(found.and_then(CardStatement::guard));
        (!closed)
            .then_some(current)
            .ok_or(RefundRefusal::StatementClosed)
    }

    /// Why a refund of `purchase` is refused now, a conflict when it no longer is.
    pub(super) async fn unbought(
        &self,
        purchase: EntryKey,
    ) -> Result<RefundProfile, RefundRefusal> {
        self.bought(purchase).await?;
        Err(WriteError::Moved.into())
    }

    /// Why the refund cannot be changed now, a conflict when it can.
    pub(super) async fn unchangeable(
        &self,
        edit: Amendment,
    ) -> Result<RefundProfile, RefundRefusal> {
        self.changeable(edit).await?;
        Err(WriteError::Moved.into())
    }

    /// Why the refund cannot be amended now, a conflict when it can.
    pub(super) async fn unamendable(
        &self,
        edit: Amendment,
    ) -> Result<RefundProfile, RefundRefusal> {
        let current = self.changeable(edit).await?;
        self.unbought(current.purchase()).await
    }

    pub(super) async fn bought(&self, key: EntryKey) -> Result<Bought, RefundRefusal> {
        let found = self.entries.by_id(key.entry_id()).await?;
        let purchase = owned_by(found, key.owner()).ok_or(RefundRefusal::UnknownExpense)?;
        let active = purchase.entry().state() == EntryState::Active;
        active.then_some(()).ok_or(RefundRefusal::ExpenseVoided)?;
        let card = purchase.entry().details().posting().paid_from().card();
        let card = card.ok_or(RefundRefusal::NotACardPurchase)?;
        Ok(Bought::new(purchase, card))
    }
}

/// The day `held` stays posted on as `values` replace it, which it does while its date stands.
pub(super) fn kept(held: &RefundDetails, values: &RefundValues) -> Option<CalendarDate> {
    (held.date() == values.date()).then(|| held.posted())
}
