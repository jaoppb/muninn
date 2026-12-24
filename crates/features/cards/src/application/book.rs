//! Register, edit, change the icon, archive, get and list.

use std::fmt;
use std::sync::Arc;

use muninn_core::calendar::{CalendarDate, Clock};
use muninn_core::event_store::{EventContext, ExpectedVersion, StreamVersion};
use muninn_core::icon::Icon;
use muninn_core::ids::UserId;
use muninn_core::money::Money;
use muninn_core::ownership::owned_by;

use super::{
    CardChange, CardRefusal, Cards, Edit, Page, PageQuery, PortError, Request, Spending,
    SpendingQuery, WriteError,
};
use crate::domain::{
    CardDetails, CardEvent, CardKey, CardProfile, CreditCard, Registration, Statement,
};

/// A card still at the version the person saw, and the request changing it.
struct Current {
    profile: CardProfile,
    request: Request,
}

/// The credit card use cases.
pub struct CardBook<R, S> {
    cards: R,
    spending: S,
    clock: Arc<dyn Clock>,
}

impl<R, S> fmt::Debug for CardBook<R, S> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("CardBook").finish_non_exhaustive()
    }
}

impl<R: Cards, S: Spending> CardBook<R, S> {
    /// The use cases over `cards`, whose purchases `spending` sums.
    #[must_use]
    pub fn new(cards: R, spending: S, clock: Arc<dyn Clock>) -> Self {
        Self {
            cards,
            spending,
            clock,
        }
    }

    /// The person's card.
    ///
    /// # Errors
    ///
    /// [`CardRefusal::Unknown`] when they have none with this id.
    pub async fn get(&self, key: CardKey) -> Result<CardProfile, CardRefusal> {
        let found = self.cards.by_id(key.card_id()).await?;
        owned_by(found, key.owner()).ok_or(CardRefusal::Unknown)
    }

    /// One page of the person's cards, archived ones included.
    ///
    /// # Errors
    ///
    /// When the store fails.
    pub async fn list(
        &self,
        owner: UserId,
        query: PageQuery,
    ) -> Result<Page<CardProfile>, CardRefusal> {
        let mut found = self.cards.list(owner, query).await?;
        let size = usize::try_from(query.size().get()).unwrap_or(usize::MAX);
        let more = found.len() > size;
        found.truncate(size);
        let last = found.last().map(|profile| profile.key().card_id());
        Ok(Page::new(found, last.filter(|_| more)))
    }

    /// A new card.
    ///
    /// # Errors
    ///
    /// When the id is taken.
    pub async fn register(
        &self,
        request: Request,
        registration: Registration,
    ) -> Result<CardProfile, CardRefusal> {
        let taken = self.cards.by_id(request.key().card_id()).await?;
        taken.is_none().then_some(()).ok_or(WriteError::IdTaken)?;
        let card = CreditCard::registered(&registration);
        let event = CardEvent::Registered(registration);
        self.cards.write(self.change(request, event)).await?;
        Ok(CardProfile::new(request.key(), card, StreamVersion::FIRST))
    }

    /// Replaces every editable value. The same values again change nothing and record nothing.
    ///
    /// # Errors
    ///
    /// When there is no such card, it changed meanwhile, is archived or the currency differs.
    pub async fn edit(&self, edit: Edit, details: CardDetails) -> Result<CardProfile, CardRefusal> {
        let current = self.current(edit).await?;
        match current.profile.card().edit(details)? {
            Some(event) => self.appended(current, event).await,
            None => Ok(current.profile),
        }
    }

    /// Another icon, or none. The same one again changes nothing and records nothing.
    ///
    /// # Errors
    ///
    /// When there is no such card or it changed meanwhile.
    pub async fn change_icon(
        &self,
        edit: Edit,
        icon: Option<Icon>,
    ) -> Result<CardProfile, CardRefusal> {
        let current = self.current(edit).await?;
        match current.profile.card().change_icon(icon) {
            Some(event) => self.appended(current, event).await,
            None => Ok(current.profile),
        }
    }

    /// Closes the card to changes, for good.
    ///
    /// # Errors
    ///
    /// When there is no such card, it changed meanwhile or is archived already.
    pub async fn archive(&self, edit: Edit) -> Result<CardProfile, CardRefusal> {
        let current = self.current(edit).await?;
        let event = current.profile.card().archive()?;
        self.appended(current, event).await
    }

    /// The card, if it is still at the version the person saw.
    async fn current(&self, edit: Edit) -> Result<Current, CardRefusal> {
        let profile = self.get(edit.request().key()).await?;
        let unchanged = profile.version() == edit.seen();
        unchanged.then_some(()).ok_or(WriteError::Stale)?;
        Ok(Current {
            profile,
            request: edit.request(),
        })
    }

    fn change(&self, request: Request, event: CardEvent) -> CardChange {
        let actor = request.key().owner();
        let context = EventContext::new(actor, self.clock.now(), request.correlation());
        CardChange::new(request.key(), event, context)
    }

    /// Stores the event and answers the card after it.
    async fn appended(
        &self,
        current: Current,
        event: CardEvent,
    ) -> Result<CardProfile, CardRefusal> {
        let Current { profile, request } = current;
        let card = profile.card().clone().after(&event)?;
        let change = self.change(request, event);
        let expected = ExpectedVersion::Exact(profile.version());
        self.cards.write(change.expecting(expected)).await?;
        let version = profile.version().advanced_by(1);
        let version = version.ok_or_else(|| PortError::Failed("the stream is full".into()))?;
        Ok(CardProfile::new(profile.key(), card, version))
    }

    /// The limit less every purchase on the card and carried interest, plus what was paid.
    /// Below zero when they exceed it.
    ///
    /// # Errors
    ///
    /// When the purchases cannot be summed.
    pub async fn available(&self, profile: &CardProfile) -> Result<Money, CardRefusal> {
        let limit = profile.card().details().limit().money();
        let query = SpendingQuery::new(profile.key(), limit.currency());
        let spent = self.spending.spent(query).await?;
        let stream = self.cards.ledger(profile.key()).await?;
        let freed = stream.ledger().freed(limit.currency())?;
        let left = limit.checked_sub(spent);
        let left = left.and_then(|left| left.checked_add(freed));
        Ok(left.map_err(|error| PortError::Failed(error.into()))?)
    }

    pub(super) const fn cards(&self) -> &R {
        &self.cards
    }

    pub(super) const fn spending(&self) -> &S {
        &self.spending
    }

    pub(super) fn clock(&self) -> &dyn Clock {
        self.clock.as_ref()
    }

    /// The statement a purchase on `date` of the person's card is on, as of today (UTC).
    ///
    /// # Errors
    ///
    /// [`CardRefusal::Unknown`] when they have no card with this id.
    pub async fn statement(
        &self,
        key: CardKey,
        date: CalendarDate,
    ) -> Result<Statement, CardRefusal> {
        self.get(key).await?;
        let history = self.cards.cycles(key.card_id()).await?;
        let closing = history.closing_after(date);
        let closing = closing.ok_or_else(|| PortError::Failed("no statement".into()))?;
        let today = self.clock.now().utc_date();
        Ok(Statement::as_of(closing, today))
    }
}
