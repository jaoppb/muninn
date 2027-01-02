//! Register, amend, void and get, for any kind of entry.

use std::fmt;
use std::sync::Arc;

use muninn_core::calendar::Clock;
use muninn_core::event_store::{EventContext, ExpectedVersion, StreamVersion};
use muninn_core::ownership::owned_by;

use super::references::Proposed;
use super::{
    AccountStandings, CardStandings, EntryChange, EntryRefusal, EntryRepository, References, Ties,
    Together, Untied,
};
use crate::application::{ItemRepository, PortError, WriteError};
use crate::domain::{Entry, EntryDetails, EntryEvent, EntryKey, EntryKind, EntryProfile, TagKind};

mod request;
mod statements;

use request::Current;
pub use request::{EntryEdit, EntryRequest, Tied};
use statements::Restated;
pub(in crate::application) use statements::statement_of;

fn fit<K: EntryKind>(details: &EntryDetails<K>) -> Result<(), EntryRefusal> {
    let fits = details.posting().installments_fit();
    fits.then_some(()).ok_or(EntryRefusal::PartTooSmall)
}

/// The use cases of one kind of entry.
pub struct EntryBook<R, P, T, A, V = Untied> {
    entries: R,
    references: References<P, T, A>,
    clock: Arc<dyn Clock>,
    ties: V,
}

impl<R, P, T, A, V> fmt::Debug for EntryBook<R, P, T, A, V> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("EntryBook").finish_non_exhaustive()
    }
}

impl<R, P, T, A> EntryBook<R, P, T, A> {
    /// The use cases over `entries`, which point at `references`. Nothing is tied to them.
    #[must_use]
    pub const fn new(entries: R, references: References<P, T, A>, clock: Arc<dyn Clock>) -> Self {
        Self {
            entries,
            references,
            clock,
            ties: Untied,
        }
    }

    /// The same use cases, asking `ties` what a void writes elsewhere.
    #[must_use]
    pub fn tied_to<V: Ties>(self, ties: V) -> EntryBook<R, P, T, A, V> {
        EntryBook {
            entries: self.entries,
            references: self.references,
            clock: self.clock,
            ties,
        }
    }
}

impl<R, P, T, A, V> EntryBook<R, P, T, A, V>
where
    R: EntryRepository,
    R::Kind: EntryKind<Counterparty = P::Kind>,
    P: ItemRepository,
    T: ItemRepository<Kind = TagKind>,
    A: AccountStandings + CardStandings,
    V: Ties,
{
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
        let tied = Tied::new(details, Together::default());
        self.register_tied(request, tied).await
    }

    /// A new entry and what is tied to it, both written or neither.
    ///
    /// # Errors
    ///
    /// When the id is taken, a reference cannot be used or what is tied changed meanwhile.
    pub async fn register_tied(
        &self,
        request: EntryRequest,
        tied: Tied<R::Kind>,
    ) -> Result<EntryProfile<R::Kind>, EntryRefusal> {
        let details = tied.details().clone();
        let with = tied.together();
        let taken = self.entries.by_id(request.key().entry_id()).await?;
        taken.is_none().then_some(()).ok_or(WriteError::IdTaken)?;
        fit(&details)?;
        let proposed = Proposed::new(request.key().owner(), &details);
        let guards = self.references.check(&proposed).await?;
        let change = self.change(request, EntryEvent::Registered(details.clone()));
        let written = self.entries.write(change, with.guarded(guards)).await;
        self.settled(written.map_err(Into::into), &proposed).await?;
        let entry = Entry::new(details);
        Ok(EntryProfile::new(
            request.key(),
            entry,
            StreamVersion::FIRST,
        ))
    }

    /// What a write answered. When something it relied on changed first, the references are
    /// checked once more: their refusal is the answer when they refuse now.
    async fn settled<W: Send>(
        &self,
        written: Result<W, EntryRefusal>,
        proposed: &Proposed<'_, R::Kind>,
    ) -> Result<W, EntryRefusal> {
        match written {
            Err(EntryRefusal::Write(WriteError::Moved)) => self.refused_now(proposed).await,
            other => other,
        }
    }

    /// Why `proposed` is refused now, a conflict when it no longer is.
    async fn refused_now<W: Send>(
        &self,
        proposed: &Proposed<'_, R::Kind>,
    ) -> Result<W, EntryRefusal> {
        self.references.check(proposed).await?;
        Err(WriteError::Moved.into())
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
        let details = details.keeping_cancellation(current.profile().entry().details());
        fit(&details)?;
        match current.profile().entry().amend(details)? {
            Some(event) => self.amended(current, event).await,
            None => Ok(current.into_profile()),
        }
    }

    /// Checks what the amendment newly points at, then records it.
    async fn amended(
        &self,
        current: Current<R::Kind>,
        event: EntryEvent<R::Kind>,
    ) -> Result<EntryProfile<R::Kind>, EntryRefusal> {
        let entry = current.profile().entry().clone();
        let after = entry.clone().after(&event)?;
        let owner = current.request().key().owner();
        let proposed = Proposed::new(owner, after.details()).keeping(entry.details());
        let guards = self.references.check(&proposed).await?;
        let change = Restated::new(owner, entry.details(), after.details());
        let key = current.profile().key();
        self.keeps_refunds(key, &change).await?;
        self.keeps_closed_statements(change).await?;
        let with = Together::default().guarded(guards);
        let recorded = self.record(current.with(with), event).await;
        self.settled(recorded, &proposed).await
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
        let key = edit.request().key();
        self.keeps_every_refund(key).await?;
        let event = self.voiding(key.owner(), current.profile().entry()).await?;
        let tie = self.ties.voiding(edit.request()).await?;
        let with = Together::default().and(tie);
        self.record(current.with(with), event).await
    }

    /// A refunded purchase cannot be voided.
    async fn keeps_every_refund(&self, key: EntryKey) -> Result<(), EntryRefusal> {
        let stream = self.entries.refunds(key).await?;
        let none = stream.refunds().refunded(None).is_none();
        none.then_some(()).ok_or(EntryRefusal::Refunded)
    }

    /// The entry, if it is still at the version the person saw.
    async fn current(&self, edit: EntryEdit) -> Result<Current<R::Kind>, EntryRefusal> {
        let profile = self.get(edit.request().key()).await?;
        let unchanged = profile.version() == edit.seen();
        unchanged.then_some(()).ok_or(WriteError::Stale)?;
        Ok(Current::new(profile, edit.request()))
    }

    fn change(&self, request: EntryRequest, event: EntryEvent<R::Kind>) -> EntryChange<R::Kind> {
        let actor = request.key().owner();
        let context = EventContext::new(actor, self.clock.now(), request.correlation());
        EntryChange::new(request.key(), event, context)
    }

    async fn record(
        &self,
        current: Current<R::Kind>,
        event: EntryEvent<R::Kind>,
    ) -> Result<EntryProfile<R::Kind>, EntryRefusal> {
        let (profile, request) = (current.profile().clone(), current.request());
        let with = current.together();
        let entry = profile.entry().clone().after(&event)?;
        let change = self.change(request, event);
        let voided = matches!(change.event(), EntryEvent::Voided);
        let since = voided.then(|| change.context().occurred_at());
        let expected = ExpectedVersion::Exact(profile.version());
        self.entries.write(change.expecting(expected), with).await?;
        let version = profile.version().advanced_by(1);
        let version = version.ok_or_else(|| PortError::Failed("the stream is full".into()))?;
        Ok(EntryProfile::new(profile.key(), entry, version).since(since))
    }
}
