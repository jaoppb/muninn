//! Register, get, amend and void.

mod checks;

use std::fmt;

use muninn_core::event_store::EventContext;

use self::checks::kept;
use super::bought::{Appending, Proposed};
use super::{
    Amendment, RefundCalendar, RefundChange, RefundDraft, RefundKey, RefundProfile, RefundRefusal,
    RefundRepository, RefundRequest, RefundValues, Today,
};
use crate::application::entry::{CardPurchase, CardStandings, CardStatement, EntryRepository};
use crate::application::{PortError, WriteError};
use crate::domain::{EntryKey, ExpenseKind, RefundEvent, Registration};

/// The refund use cases.
pub struct RefundBook<R, A, D> {
    entries: R,
    cards: A,
    calendar: RefundCalendar<D>,
}

impl<R, A, D> fmt::Debug for RefundBook<R, A, D> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("RefundBook").finish_non_exhaustive()
    }
}

impl<R, A, D> RefundBook<R, A, D>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    A: CardStandings,
    D: Today,
{
    /// The refunds of the purchases of `entries`, on the cards of `cards`.
    #[must_use]
    pub const fn new(entries: R, cards: A, calendar: RefundCalendar<D>) -> Self {
        Self {
            entries,
            cards,
            calendar,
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
        let found = RefundProfile::new(current.purchase(), current.refund().clone(), version);
        Ok(found.since(current.stream().voided().time_of(key.refund_id())))
    }

    /// The statement the refund is on.
    ///
    /// # Errors
    ///
    /// When the card cannot be read.
    pub async fn statement(&self, found: &RefundProfile) -> Result<CardStatement, RefundRefusal> {
        let registration = found.refund().registration();
        let owner = found.purchase().owner();
        let posted = registration.details().posted();
        let asked = CardPurchase::new(owner, registration.card(), posted);
        let statement = self.cards.statement(asked).await?;
        Ok(statement.ok_or_else(|| PortError::Failed("no such card".into()))?)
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
        let purchase = EntryKey::new(request.key().owner(), draft.purchase());
        let written = self.registered(request, &draft).await;
        match written {
            Err(RefundRefusal::Write(WriteError::Moved)) => self.unbought(purchase).await,
            other => other,
        }
    }

    async fn registered(
        &self,
        request: RefundRequest,
        draft: &RefundDraft,
    ) -> Result<RefundProfile, RefundRefusal> {
        let owner = request.key().owner();
        let bought = self.bought(EntryKey::new(owner, draft.purchase())).await?;
        let stream = self.entries.refunds(bought.purchase().key()).await?;
        let values = draft.values();
        let proposed = Proposed::new(values, None);
        bought.takes(&stream, proposed)?;
        let rule = self.cards.refund_rule(owner, bought.card()).await?;
        let posted = self.posted(owner, values.date()).await?;
        let details = values.details(rule).posted_on(posted);
        let registration = Registration::new(request.key().refund_id(), bought.card(), details);
        let appending = Appending::new(request, bought.purchase().key(), stream);
        let appending = appending.relying([bought.guard()]);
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
        let written = self.amended(edit, &values).await;
        match written {
            Err(RefundRefusal::Write(WriteError::Moved)) => self.unamendable(edit).await,
            other => other,
        }
    }

    async fn amended(
        &self,
        edit: Amendment,
        values: &RefundValues,
    ) -> Result<RefundProfile, RefundRefusal> {
        let current = self.changeable(edit).await?;
        let bought = self.bought(current.purchase()).await?;
        let except = Some(edit.request().key().refund_id());
        let proposed = Proposed::new(values, except);
        bought.takes(current.stream(), proposed)?;
        let held = current.refund().registration().details();
        let owner = edit.request().key().owner();
        let posted = match kept(held, values) {
            Some(day) => day,
            None => self.posted(owner, values.date()).await?,
        };
        let details = values.details(held.terms().rule()).posted_on(posted);
        let changed = (*held != details).then_some(details);
        let refund = edit.request().key().refund_id();
        let event = changed.map(|details| RefundEvent::Amended(refund, details));
        let appending = current.appending(edit.request());
        let appending = appending.relying([bought.guard()]);
        match event {
            Some(event) => self.recorded(appending, event).await,
            None => self.get(edit.request().key()).await,
        }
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
        let appending = current.appending(edit.request());
        let written = self.recorded(appending, event).await;
        match written {
            Err(RefundRefusal::Write(WriteError::Moved)) => self.unchangeable(edit).await,
            other => other,
        }
    }

    async fn recorded(
        &self,
        appending: Appending,
        event: RefundEvent,
    ) -> Result<RefundProfile, RefundRefusal> {
        let (request, purchase) = (appending.request(), appending.purchase());
        let actor = request.key().owner();
        let context = EventContext::new(actor, self.calendar.now(), request.correlation());
        let change = RefundChange::new(purchase, event, context);
        let change = change.expecting(appending.stream().expected());
        self.entries.record(change, appending.with()).await?;
        self.get(request.key()).await
    }
}
