//! Register, edit, archive, get and list.

use std::fmt;
use std::sync::Arc;

use muninn_core::calendar::Clock;
use muninn_core::event_store::{EventContext, ExpectedVersion, StreamVersion};
use muninn_core::ids::UserId;
use muninn_core::ownership::owned_by;

use super::{
    CardChange, CardRefusal, Cards, Edit, Page, PageQuery, PortError, Request, Spending, WriteError,
};
use crate::domain::{CardDetails, CardEvent, CardKey, CardProfile, CreditCard};

/// A card still at the version the person saw, and the request changing it.
struct Current {
    profile: CardProfile,
    request: Request,
}

/// The credit card use cases.
pub struct CardBook<R, S> {
    pub(super) cards: R,
    pub(super) spending: S,
    pub(super) clock: Arc<dyn Clock>,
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
        details: CardDetails,
    ) -> Result<CardProfile, CardRefusal> {
        let taken = self.cards.by_id(request.key().card_id()).await?;
        taken.is_none().then_some(()).ok_or(WriteError::IdTaken)?;
        let event = CardEvent::Registered(details.clone());
        self.cards.write(self.change(request, event)).await?;
        let card = CreditCard::new(details);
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
}
