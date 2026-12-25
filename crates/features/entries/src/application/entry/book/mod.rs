//! Register, amend, void and get, for any kind of entry.

use std::fmt;
use std::sync::Arc;

use muninn_core::calendar::Clock;
use muninn_core::event_store::{EventContext, ExpectedVersion, StreamVersion};
use muninn_core::ids::CorrelationId;
use muninn_core::ownership::owned_by;

use super::references::Proposed;
use super::{
    AccountStandings, CardStandings, EntryChange, EntryRefusal, EntryRepository, References,
};
use crate::application::{ItemRepository, PortError, WriteError};
use crate::domain::{Entry, EntryDetails, EntryEvent, EntryKey, EntryKind, EntryProfile, TagKind};

mod statements;

use statements::Restated;
pub(in crate::application) use statements::statement_of;

fn fit<K: EntryKind>(details: &EntryDetails<K>) -> Result<(), EntryRefusal> {
    let fits = details.posting().installments_fit();
    fits.then_some(()).ok_or(EntryRefusal::PartTooSmall)
}

/// The acting person, the entry they name and the request that asks.
#[derive(Debug, Clone, Copy)]
pub struct EntryRequest {
    key: EntryKey,
    correlation: CorrelationId,
}

impl EntryRequest {
    /// The request `correlation` about `key`, whose owner is the acting user.
    #[must_use]
    pub const fn new(key: EntryKey, correlation: CorrelationId) -> Self {
        Self { key, correlation }
    }
}

/// A change to an entry the person saw at a version.
#[derive(Debug, Clone, Copy)]
pub struct EntryEdit {
    request: EntryRequest,
    seen: StreamVersion,
}

impl EntryEdit {
    /// A change to what was seen at `seen`.
    #[must_use]
    pub const fn new(request: EntryRequest, seen: StreamVersion) -> Self {
        Self { request, seen }
    }
}

/// An entry still at the version the person saw, and the request changing it.
struct Current<K: EntryKind> {
    profile: EntryProfile<K>,
    request: EntryRequest,
}

/// The use cases of one kind of entry.
pub struct EntryBook<R, P, T, A> {
    entries: R,
    references: References<P, T, A>,
    clock: Arc<dyn Clock>,
}

impl<R, P, T, A> fmt::Debug for EntryBook<R, P, T, A> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("EntryBook").finish_non_exhaustive()
    }
}

impl<R, P, T, A> EntryBook<R, P, T, A>
where
    R: EntryRepository,
    R::Kind: EntryKind<Counterparty = P::Kind>,
    P: ItemRepository,
    T: ItemRepository<Kind = TagKind>,
    A: AccountStandings + CardStandings,
{
    /// The use cases over `entries`, which point at `references`.
    #[must_use]
    pub fn new(entries: R, references: References<P, T, A>, clock: Arc<dyn Clock>) -> Self {
        Self {
            entries,
            references,
            clock,
        }
    }

    /// The person's entry, voided or not.
    ///
    /// # Errors
    ///
    /// [`EntryRefusal::Unknown`] when they have none with this id.
    pub async fn get(&self, key: EntryKey) -> Result<EntryProfile<R::Kind>, EntryRefusal> {
        let found = self.entries.by_id(key.entry_id()).await?;
        owned_by(found, key.owner()).ok_or(EntryRefusal::Unknown)
    }

    /// A new entry.
    ///
    /// # Errors
    ///
    /// When the id is taken or a reference cannot be used.
    pub async fn register(
        &self,
        request: EntryRequest,
        details: EntryDetails<R::Kind>,
    ) -> Result<EntryProfile<R::Kind>, EntryRefusal> {
        let taken = self.entries.by_id(request.key.entry_id()).await?;
        taken.is_none().then_some(()).ok_or(WriteError::IdTaken)?;
        fit(&details)?;
        let proposed = Proposed::new(request.key.owner(), &details);
        self.references.check(proposed).await?;
        let event = EntryEvent::Registered(details.clone());
        self.entries.write(self.change(request, event)).await?;
        let entry = Entry::new(details);
        Ok(EntryProfile::new(request.key, entry, StreamVersion::FIRST))
    }

    /// Replaces the values. The same values again change nothing and record nothing.
    ///
    /// # Errors
    ///
    /// When there is no such entry, it changed meanwhile, it is voided or a new reference cannot
    /// be used.
    pub async fn amend(
        &self,
        edit: EntryEdit,
        details: EntryDetails<R::Kind>,
    ) -> Result<EntryProfile<R::Kind>, EntryRefusal> {
        let current = self.current(edit).await?;
        let details = details.keeping_cancellation(current.profile.entry().details());
        fit(&details)?;
        match current.profile.entry().amend(details)? {
            Some(event) => self.amended(current, event).await,
            None => Ok(current.profile),
        }
    }

    /// Checks what the amendment newly points at, then records it.
    async fn amended(
        &self,
        current: Current<R::Kind>,
        event: EntryEvent<R::Kind>,
    ) -> Result<EntryProfile<R::Kind>, EntryRefusal> {
        let entry = current.profile.entry();
        let after = entry.clone().after(&event)?;
        let owner = current.request.key.owner();
        let proposed = Proposed::new(owner, after.details()).keeping(entry.details());
        self.references.check(proposed).await?;
        let change = Restated::new(owner, entry.details(), after.details());
        let key = current.profile.key();
        self.keeps_refunds(key, &change).await?;
        self.keeps_closed_statements(change).await?;
        self.record(current, event).await
    }

    /// Stops the entry from counting, for good. A card purchase keeps the installments that are
    /// on closed statements, and only those.
    ///
    /// # Errors
    ///
    /// When there is no such entry, it changed meanwhile, is voided already or is wholly on closed
    /// statements.
    pub async fn void(&self, edit: EntryEdit) -> Result<EntryProfile<R::Kind>, EntryRefusal> {
        let current = self.current(edit).await?;
        let owner = edit.request.key.owner();
        self.keeps_every_refund(edit.request.key).await?;
        let event = self.voiding(owner, current.profile.entry()).await?;
        self.record(current, event).await
    }

    /// A refunded purchase cannot be voided.
    async fn keeps_every_refund(&self, key: EntryKey) -> Result<(), EntryRefusal> {
        let stream = self.entries.refunds(key).await?;
        let none = stream.refunds().refunded(None).is_none();
        none.then_some(()).ok_or(EntryRefusal::Refunded)
    }

    /// The entry, if it is still at the version the person saw.
    async fn current(&self, edit: EntryEdit) -> Result<Current<R::Kind>, EntryRefusal> {
        let profile = self.get(edit.request.key).await?;
        let unchanged = profile.version() == edit.seen;
        unchanged.then_some(()).ok_or(WriteError::Stale)?;
        Ok(Current {
            profile,
            request: edit.request,
        })
    }

    fn change(&self, request: EntryRequest, event: EntryEvent<R::Kind>) -> EntryChange<R::Kind> {
        let actor = request.key.owner();
        let context = EventContext::new(actor, self.clock.now(), request.correlation);
        EntryChange::new(request.key, event, context)
    }

    async fn record(
        &self,
        current: Current<R::Kind>,
        event: EntryEvent<R::Kind>,
    ) -> Result<EntryProfile<R::Kind>, EntryRefusal> {
        let Current { profile, request } = current;
        let entry = profile.entry().clone().after(&event)?;
        let change = self.change(request, event);
        let voided = matches!(change.event(), EntryEvent::Voided);
        let since = voided.then(|| change.context().occurred_at());
        let expected = ExpectedVersion::Exact(profile.version());
        self.entries.write(change.expecting(expected)).await?;
        let version = profile.version().advanced_by(1);
        let version = version.ok_or_else(|| PortError::Failed("the stream is full".into()))?;
        Ok(EntryProfile::new(profile.key(), entry, version).since(since))
    }
}
