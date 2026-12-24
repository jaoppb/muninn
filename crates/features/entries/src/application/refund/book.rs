//! Register, get, amend and void.

use std::fmt;
use std::sync::Arc;

use muninn_core::calendar::{CalendarDate, Clock};
use muninn_core::event_store::EventContext;
use muninn_core::ownership::owned_by;

use super::bought::{Appending, Bought, Current, Proposed};
use super::{
    Amendment, RefundChange, RefundDraft, RefundKey, RefundProfile, RefundRefusal,
    RefundRepository, RefundRequest, RefundValues,
};
use crate::application::entry::{CardPurchase, CardStandings, CardStatement, EntryRepository};
use crate::application::{PortError, WriteError};
use crate::domain::{
    EntryKey, EntryState, ExpenseKind, RefundDetails, RefundError, RefundEvent, Registration,
};

/// The refund use cases.
pub struct RefundBook<R, A> {
    entries: R,
    cards: A,
    clock: Arc<dyn Clock>,
}

impl<R, A> fmt::Debug for RefundBook<R, A> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("RefundBook").finish_non_exhaustive()
    }
}

impl<R, A> RefundBook<R, A>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    A: CardStandings,
{
    /// The refunds of the purchases of `entries`, on the cards of `cards`.
    #[must_use]
    pub const fn new(entries: R, cards: A, clock: Arc<dyn Clock>) -> Self {
        Self {
            entries,
            cards,
            clock,
        }
    }

    /// The person's refund, voided or not.
    ///
    /// # Errors
    ///
    /// [`RefundRefusal::Unknown`] when they have none with this id.
    pub async fn get(&self, key: RefundKey) -> Result<RefundProfile, RefundRefusal> {
        let current = self.current(key).await?;
        let version = current.stream().version();
        let version = version.ok_or(RefundRefusal::Unknown)?;
        Ok(RefundProfile::new(
            current.purchase(),
            current.refund().clone(),
            version,
        ))
    }

    /// The closing date of the statement the refund is on.
    ///
    /// # Errors
    ///
    /// When the card cannot be read.
    pub async fn statement_closing(
        &self,
        found: &RefundProfile,
    ) -> Result<CalendarDate, RefundRefusal> {
        let registration = found.refund().registration();
        let owner = found.purchase().owner();
        let posted = registration.details().posted();
        let asked = CardPurchase::new(owner, registration.card(), posted);
        let statement = self.cards.statement(asked).await?;
        let statement = statement.ok_or_else(|| PortError::Failed("no such card".into()))?;
        Ok(statement.closing())
    }

    /// A new refund of a card purchase of the person.
    ///
    /// # Errors
    ///
    /// When the id is taken, the expense cannot be refunded or the values do not fit it.
    pub async fn register(
        &self,
        request: RefundRequest,
        draft: RefundDraft,
    ) -> Result<RefundProfile, RefundRefusal> {
        let taken = self.entries.purchase_of(request.key().refund_id()).await?;
        taken.is_none().then_some(()).ok_or(WriteError::IdTaken)?;
        let owner = request.key().owner();
        let bought = self.bought(EntryKey::new(owner, draft.purchase())).await?;
        let stream = self.entries.refunds(bought.purchase().key()).await?;
        let values = draft.values();
        let proposed = Proposed::new(values, None);
        bought.takes(&stream, proposed)?;
        let rule = self.cards.refund_rule(owner, bought.card()).await?;
        let details = values.details(rule).posted_on(self.posted(values.date()));
        let registration = Registration::new(request.key().refund_id(), bought.card(), details);
        let appending = Appending::new(request, bought.purchase().key(), stream);
        self.recorded(appending, RefundEvent::Registered(registration))
            .await
    }

    /// Replaces the values of a refund. The same values again change nothing and record nothing.
    ///
    /// # Errors
    ///
    /// When there is no such refund, it changed meanwhile, is voided, is on a closed statement
    /// or the values do not fit the purchase.
    pub async fn amend(
        &self,
        edit: Amendment,
        values: RefundValues,
    ) -> Result<RefundProfile, RefundRefusal> {
        let current = self.changeable(edit).await?;
        let bought = self.bought(current.purchase()).await?;
        let except = Some(edit.request().key().refund_id());
        let proposed = Proposed::new(&values, except);
        bought.takes(current.stream(), proposed)?;
        let held = current.refund().registration().details();
        let details = self.restated(held, &values);
        let changed = (*held != details).then_some(details);
        let refund = edit.request().key().refund_id();
        let event = changed.map(|details| RefundEvent::Amended(refund, details));
        let appending = current.appending(edit.request());
        match event {
            Some(event) => self.recorded(appending, event).await,
            None => self.get(edit.request().key()).await,
        }
    }

    /// `values` as they replace `held`, which stays posted where it was while its date does.
    fn restated(&self, held: &RefundDetails, values: &RefundValues) -> RefundDetails {
        let kept = (held.date() == values.date()).then(|| held.posted());
        let posted = kept.unwrap_or_else(|| self.posted(values.date()));
        values.details(held.terms().rule()).posted_on(posted)
    }

    /// Stops a refund from counting, for good.
    ///
    /// # Errors
    ///
    /// When there is no such refund, it changed meanwhile, is voided or is on a closed
    /// statement.
    pub async fn void(&self, edit: Amendment) -> Result<RefundProfile, RefundRefusal> {
        let current = self.changeable(edit).await?;
        let event = RefundEvent::Voided(edit.request().key().refund_id());
        self.recorded(current.appending(edit.request()), event)
            .await
    }

    /// The day that places a refund dated `date`: that day, or today when it is later, so that a
    /// closed statement takes nothing.
    fn posted(&self, date: CalendarDate) -> CalendarDate {
        date.max(self.clock.now().utc_date())
    }

    async fn current(&self, key: RefundKey) -> Result<Current, RefundRefusal> {
        let purchase = self.entries.purchase_of(key.refund_id()).await?;
        let purchase = purchase.filter(|found| found.owner() == key.owner());
        let purchase = purchase.ok_or(RefundRefusal::Unknown)?;
        let stream = self.entries.refunds(purchase).await?;
        let refund = stream.refunds().find(key.refund_id()).cloned();
        let refund = refund.ok_or(RefundRefusal::Unknown)?;
        Ok(Current::new(purchase, stream, refund))
    }

    /// The refund, if it is at the version seen, counts and its statement is open.
    async fn changeable(&self, edit: Amendment) -> Result<Current, RefundRefusal> {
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
        (!closed)
            .then_some(current)
            .ok_or(RefundRefusal::StatementClosed)
    }

    async fn bought(&self, key: EntryKey) -> Result<Bought, RefundRefusal> {
        let found = self.entries.by_id(key.entry_id()).await?;
        let purchase = owned_by(found, key.owner()).ok_or(RefundRefusal::UnknownExpense)?;
        let active = purchase.entry().state() == EntryState::Active;
        active.then_some(()).ok_or(RefundRefusal::ExpenseVoided)?;
        let card = purchase.entry().details().posting().paid_from().card();
        let card = card.ok_or(RefundRefusal::NotACardPurchase)?;
        Ok(Bought::new(purchase, card))
    }

    async fn recorded(
        &self,
        appending: Appending,
        event: RefundEvent,
    ) -> Result<RefundProfile, RefundRefusal> {
        let (request, purchase) = (appending.request(), appending.purchase());
        let actor = request.key().owner();
        let context = EventContext::new(actor, self.clock.now(), request.correlation());
        let change = RefundChange::new(purchase, event, context);
        let change = change.expecting(appending.stream().expected());
        self.entries.record(change).await?;
        self.get(request.key()).await
    }
}
