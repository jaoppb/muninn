//! Declare, change, stop and read a person's recurrences.

use std::fmt;
use std::sync::Arc;

use muninn_core::calendar::Clock;
use muninn_core::event_store::{Aggregate as _, EventContext, NonEmpty, StreamVersion};
use muninn_core::ids::UserId;

use super::references::Asked;
use super::{
    DateRange, Outside, Page, PageQuery, RecurrenceBookPorts, RecurrenceRefusal, RecurrenceRequest,
    RecurrenceView, RecurrenceWrite, Recurrences as _, Today as _, WriteError,
};
use crate::domain::{
    Declaration, Occurrence, Recurrence, RecurrenceEvent, RecurrenceKey, RecurrenceProfile,
};

/// The use cases of recurrences.
pub struct RecurrenceBook<P: RecurrenceBookPorts> {
    store: P::Store,
    outside: Outside<P>,
    clock: Arc<dyn Clock>,
}

impl<P: RecurrenceBookPorts> fmt::Debug for RecurrenceBook<P> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RecurrenceBook")
            .finish_non_exhaustive()
    }
}

impl<P: RecurrenceBookPorts> RecurrenceBook<P> {
    /// A book that tells the time with `clock`.
    #[must_use]
    pub fn new(store: P::Store, outside: Outside<P>, clock: Arc<dyn Clock>) -> Self {
        Self {
            store,
            outside,
            clock,
        }
    }

    pub(super) const fn store(&self) -> &P::Store {
        &self.store
    }

    pub(super) const fn outside(&self) -> &Outside<P> {
        &self.outside
    }

    /// Declares a recurrence.
    ///
    /// # Errors
    ///
    /// When the id is taken, a record is refused or the rule gives no date.
    pub async fn declare(
        &self,
        request: RecurrenceRequest,
        declaration: Declaration,
    ) -> Result<RecurrenceView, RecurrenceRefusal> {
        let owner = request.key().owner();
        let taken = self.store.load(request.key()).await?;
        taken.is_none().then_some(()).ok_or(WriteError::IdTaken)?;
        let asked = Asked::new(owner, declaration.plan().terms());
        asked.check(self.outside.catalog()).await?;
        let today = self.outside.today().today(owner).await?;
        let event = declaration.declared_on(today)?;
        let recurrence = Recurrence::apply(None, &event)?;
        let events = NonEmpty::new(event);
        self.store.write(self.change(request, events)).await?;
        let profile = RecurrenceProfile::new(request.key(), recurrence, StreamVersion::FIRST);
        Ok(RecurrenceView::seen_on(profile, today))
    }

    /// One recurrence.
    ///
    /// # Errors
    ///
    /// When there is none.
    pub async fn get(&self, key: RecurrenceKey) -> Result<RecurrenceView, RecurrenceRefusal> {
        let profile = self.profile(key).await?;
        let today = self.outside.today().today(key.owner()).await?;
        Ok(RecurrenceView::seen_on(profile, today))
    }

    /// A page of `owner`'s recurrences.
    ///
    /// # Errors
    ///
    /// When a store fails.
    pub async fn list(&self, owner: UserId, query: PageQuery) -> Result<Page, RecurrenceRefusal> {
        let found = self.store.page(owner, query).await?;
        let today = self.outside.today().today(owner).await?;
        let views = found.into_iter();
        let views = views.map(|profile| RecurrenceView::seen_on(profile, today));
        Ok(Page::from_found(query, views.collect()))
    }

    /// The dates one recurrence gives in `range`.
    ///
    /// # Errors
    ///
    /// When there is no such recurrence.
    pub async fn dates(
        &self,
        key: RecurrenceKey,
        range: DateRange,
    ) -> Result<Vec<Occurrence>, RecurrenceRefusal> {
        let profile = self.profile(key).await?;
        Ok(profile.recurrence().dates(range.first(), range.last()))
    }

    pub(super) async fn profile(
        &self,
        key: RecurrenceKey,
    ) -> Result<RecurrenceProfile, RecurrenceRefusal> {
        let found = self.store.load(key).await?;
        found.ok_or(RecurrenceRefusal::Unknown)
    }

    pub(super) fn change(
        &self,
        request: RecurrenceRequest,
        events: NonEmpty<RecurrenceEvent>,
    ) -> RecurrenceWrite {
        let actor = request.key().owner();
        let context = EventContext::new(actor, self.clock.now(), request.correlation());
        RecurrenceWrite::new(request.key(), events, context)
    }
}
