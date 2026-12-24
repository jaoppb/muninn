//! Register, get, amend and void.

use std::fmt;
use std::sync::Arc;

use muninn_core::calendar::{CalendarDate, Clock};
use muninn_core::event_store::{EventContext, StreamVersion};
use muninn_core::ids::CorrelationId;
use muninn_core::money::InstallmentRefund;
use muninn_core::ownership::owned_by;
use muninn_core::text::Note;

use super::{RefundChange, RefundKey, RefundRefusal, RefundRepository, RefundStream};
use crate::application::entry::{CardPurchase, CardStandings, EntryRepository};
use crate::application::{PortError, WriteError};
use crate::domain::{
    Amount, CardId, EntryId, EntryKey, EntryProfile, EntryState, ExpenseKind, Refund,
    RefundDetails, RefundError, RefundEvent, RefundTerms, Registration,
};

/// The request changing a refund, and the request it belongs to.
#[derive(Debug, Clone, Copy)]
pub struct RefundRequest {
    key: RefundKey,
    correlation: CorrelationId,
}

impl RefundRequest {
    /// A request about `key`.
    #[must_use]
    pub const fn new(key: RefundKey, correlation: CorrelationId) -> Self {
        Self { key, correlation }
    }
}

/// What the person states about a refund. Without a rule, a new one takes the card's and an
/// amended one keeps its own.
#[derive(Debug, Clone)]
pub struct RefundValues {
    amount: Amount,
    date: CalendarDate,
    rule: Option<InstallmentRefund>,
    note: Option<Note>,
}

impl RefundValues {
    /// `amount` on `date`, with no rule and no note.
    #[must_use]
    pub const fn new(amount: Amount, date: CalendarDate) -> Self {
        Self {
            amount,
            date,
            rule: None,
            note: None,
        }
    }

    /// The same refunding installments by `rule`.
    #[must_use]
    pub const fn ruled(mut self, rule: Option<InstallmentRefund>) -> Self {
        self.rule = rule;
        self
    }

    /// The same with `note`.
    #[must_use]
    pub fn noted(mut self, note: Option<Note>) -> Self {
        self.note = note;
        self
    }

    fn details(&self, rule: InstallmentRefund) -> RefundDetails {
        let terms = RefundTerms::new(self.rule.unwrap_or(rule), self.note.clone());
        RefundDetails::new(self.amount, self.date, terms)
    }
}

/// A change to the refund, at the version the person saw.
#[derive(Debug, Clone, Copy)]
pub struct Amendment {
    request: RefundRequest,
    seen: StreamVersion,
}

impl Amendment {
    /// `request` having seen `seen`.
    #[must_use]
    pub const fn new(request: RefundRequest, seen: StreamVersion) -> Self {
        Self { request, seen }
    }
}

/// A refund as it stands, and the version of its purchase's refunds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefundProfile {
    purchase: EntryKey,
    refund: Refund,
    version: StreamVersion,
}

impl RefundProfile {
    /// The purchase it refunds.
    #[must_use]
    pub const fn purchase(&self) -> EntryKey {
        self.purchase
    }

    /// The refund.
    #[must_use]
    pub const fn refund(&self) -> &Refund {
        &self.refund
    }

    /// The version an action on it names.
    #[must_use]
    pub const fn version(&self) -> StreamVersion {
        self.version
    }
}

/// A refund as read before a change.
struct Current {
    purchase: EntryKey,
    stream: RefundStream,
    refund: Refund,
}

/// A card purchase that can be refunded.
struct Bought {
    purchase: EntryProfile<ExpenseKind>,
    card: CardId,
}

impl Bought {
    /// Refuses values the purchase cannot take; `except` is the refund being restated.
    fn takes(
        &self,
        stream: &RefundStream,
        values: &RefundValues,
        except: Option<&Refund>,
    ) -> Result<(), RefundRefusal> {
        let posting = self.purchase.entry().details().posting();
        let currency = posting.amount().money().currency();
        let same = values.amount.money().currency() == currency;
        same.then_some(()).ok_or(RefundRefusal::Currency)?;
        let after = values.date >= posting.date();
        after.then_some(()).ok_or(RefundRefusal::BeforePurchase)?;
        let except = except.map(|found| found.registration().refund_id());
        let fits = stream
            .refunds()
            .fits(posting.amount(), values.amount, except);
        Ok(fits.then_some(()).ok_or(RefundRefusal::ExceedsPurchase)?)
    }
}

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
        let version = current.stream.version();
        Ok(RefundProfile {
            purchase: current.purchase,
            refund: current.refund,
            version: version.ok_or(RefundRefusal::Unknown)?,
        })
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
        let registration = found.refund.registration();
        let owner = found.purchase.owner();
        let posted = registration.details().posted();
        let asked = CardPurchase::new(owner, registration.card(), posted);
        let statement = self.cards.statement(asked).await?;
        let statement = statement.ok_or_else(|| PortError::Failed("no such card".into()))?;
        Ok(statement.closing())
    }

    /// A new refund of the person's card purchase `purchase`.
    ///
    /// # Errors
    ///
    /// When the id is taken, the expense cannot be refunded or the values do not fit it.
    pub async fn register(
        &self,
        request: RefundRequest,
        purchase: EntryId,
        values: RefundValues,
    ) -> Result<RefundProfile, RefundRefusal> {
        let taken = self.entries.purchase_of(request.key.refund_id()).await?;
        taken.is_none().then_some(()).ok_or(WriteError::IdTaken)?;
        let owner = request.key.owner();
        let bought = self.bought(EntryKey::new(owner, purchase)).await?;
        let stream = self.entries.refunds(bought.purchase.key()).await?;
        bought.takes(&stream, &values, None)?;
        let rule = self.cards.refund_rule(owner, bought.card).await?;
        let details = values.details(rule).posted_on(self.posted(values.date));
        let registration = Registration::new(request.key.refund_id(), bought.card, details);
        let event = RefundEvent::Registered(registration);
        self.recorded(request, (bought.purchase.key(), stream), event)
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
        let bought = self.bought(current.purchase).await?;
        bought.takes(&current.stream, &values, Some(&current.refund))?;
        let held = current.refund.registration().details();
        let posted = if held.date() == values.date {
            held.posted()
        } else {
            self.posted(values.date)
        };
        let details = values.details(held.terms().rule()).posted_on(posted);
        if *held == details {
            return self.get(edit.request.key).await;
        }
        let event = RefundEvent::Amended(edit.request.key.refund_id(), details);
        let at = (current.purchase, current.stream);
        self.recorded(edit.request, at, event).await
    }

    /// Stops a refund from counting, for good.
    ///
    /// # Errors
    ///
    /// When there is no such refund, it changed meanwhile, is voided or is on a closed
    /// statement.
    pub async fn void(&self, edit: Amendment) -> Result<RefundProfile, RefundRefusal> {
        let current = self.changeable(edit).await?;
        let event = RefundEvent::Voided(edit.request.key.refund_id());
        let at = (current.purchase, current.stream);
        self.recorded(edit.request, at, event).await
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
        Ok(Current {
            purchase,
            refund: refund.ok_or(RefundRefusal::Unknown)?,
            stream,
        })
    }

    /// The refund, if it is at the version seen, counts and its statement is open.
    async fn changeable(&self, edit: Amendment) -> Result<Current, RefundRefusal> {
        let current = self.current(edit.request.key).await?;
        let unchanged = current.stream.version() == Some(edit.seen);
        unchanged.then_some(()).ok_or(WriteError::Stale)?;
        let active = current.refund.state() == EntryState::Active;
        active.then_some(()).ok_or(RefundError::Voided)?;
        let registration = current.refund.registration();
        let posted = registration.details().posted();
        let owner = edit.request.key.owner();
        let asked = CardPurchase::new(owner, registration.card(), posted);
        let found = self.cards.statement(asked).await?;
        let closed = found.is_some_and(|statement| statement.is_closed());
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
        Ok(Bought { purchase, card })
    }

    async fn recorded(
        &self,
        request: RefundRequest,
        (purchase, stream): (EntryKey, RefundStream),
        event: RefundEvent,
    ) -> Result<RefundProfile, RefundRefusal> {
        let actor = request.key.owner();
        let context = EventContext::new(actor, self.clock.now(), request.correlation);
        let change = RefundChange::new(purchase, event, context);
        let change = change.expecting(stream.expected());
        self.entries.record(change).await?;
        self.get(request.key).await
    }
}
