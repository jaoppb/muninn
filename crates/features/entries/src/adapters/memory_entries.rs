//! The in-memory fake of [`EntryRepository`] and [`AccountFlows`], folding in-memory events.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt;
use std::future::{Future, ready};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use muninn_core::calendar::Instant;
use muninn_core::event_store::{
    Aggregate as _, AppendError, Cause, EventStream as _, ExpectedVersion, LoadError, LoadedStream,
    NonEmpty, StreamRef, StreamWrite,
};
use muninn_core::ids::UserId;
use muninn_core::money::Money;
use muninn_shared::store::events::MemoryEventStream;

use super::memory_refunds::MemoryRefunds;
use crate::application::{
    AccountFlows, CardCharge, CardCharges, CardQuery, EntryChange, EntryRepository, FlowQuery,
    PortError, RefundChange, RefundRepository, RefundStream, WriteError,
};
use crate::domain::{
    Entry, EntryEvent, EntryId, EntryKey, EntryKind, EntryProfile, EntryState, ExpenseKind,
    IncomeKind, RefundId,
};

/// Entries of one kind in memory. Clones share them.
#[derive(Clone)]
pub struct MemoryEntries<K: EntryKind> {
    events: MemoryEventStream<Entry<K>>,
    registered: Arc<Mutex<Vec<EntryKey>>>,
    refunds: MemoryRefunds,
    voided: Arc<Mutex<HashMap<EntryId, Instant>>>,
}

/// Expenses in memory.
pub type MemoryExpenses = MemoryEntries<ExpenseKind>;
/// Incomes in memory.
pub type MemoryIncomes = MemoryEntries<IncomeKind>;

impl<K: EntryKind> Default for MemoryEntries<K> {
    fn default() -> Self {
        Self {
            events: MemoryEventStream::default(),
            registered: Arc::default(),
            refunds: MemoryRefunds::default(),
            voided: Arc::default(),
        }
    }
}

impl<K: EntryKind> fmt::Debug for MemoryEntries<K> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("MemoryEntries")
    }
}

fn failed(error: impl Into<Cause>) -> PortError {
    PortError::Failed(error.into())
}

fn profile<K: EntryKind>(
    key: EntryKey,
    stream: LoadedStream<Entry<K>>,
) -> Result<Option<EntryProfile<K>>, PortError> {
    let version = stream.version();
    let events = stream.into_events();
    let entry = Entry::fold(&events).map_err(failed)?;
    Ok(entry.map(|entry| EntryProfile::new(key, entry, version)))
}

/// What `entry` adds to the sum of `query`. Money in is positive, money out negative.
fn flow<K: EntryKind>(entry: &Entry<K>, query: FlowQuery) -> Option<i64> {
    let posting = entry.details().posting();
    let money = posting.amount().money();
    let counts = entry.state() == EntryState::Active
        && posting.paid_from().account() == Some(query.account())
        && posting.date() >= query.from()
        && money.currency() == query.currency();
    counts.then(|| K::FLOW.signed(money.minor_units()))
}

impl<K: EntryKind> MemoryEntries<K> {
    fn registered(&self) -> MutexGuard<'_, Vec<EntryKey>> {
        self.registered
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn voided(&self) -> MutexGuard<'_, HashMap<EntryId, Instant>> {
        self.voided.lock().unwrap_or_else(PoisonError::into_inner)
    }

    async fn folded(&self, key: EntryKey) -> Result<Option<EntryProfile<K>>, PortError> {
        let stream = StreamRef::new(key.owner(), key.entry_id());
        let found = match self.events.load(stream).await {
            Err(LoadError::NotFound) => return Ok(None),
            other => other.map_err(failed)?,
        };
        let since = self.voided().get(&key.entry_id()).copied();
        Ok(profile(key, found)?.map(|found| found.since(since)))
    }
}

async fn profiles<K: EntryKind>(
    entries: &MemoryEntries<K>,
    keys: Vec<EntryKey>,
) -> Result<Vec<EntryProfile<K>>, PortError> {
    let mut found = Vec::new();
    for key in keys {
        found.extend(entries.folded(key).await?);
    }
    Ok(found)
}

async fn summed<K: EntryKind>(
    entries: &MemoryEntries<K>,
    keys: Vec<EntryKey>,
    query: FlowQuery,
) -> Result<Money, PortError> {
    let mut moved = Vec::new();
    for key in keys {
        let found = entries.folded(key).await?;
        moved.extend(found.and_then(|profile| flow(profile.entry(), query)));
    }
    let sum = moved.into_iter().try_fold(0_i64, i64::checked_add);
    let sum = sum.ok_or_else(|| failed("the sum is out of range"))?;
    Ok(Money::new(sum, query.currency()))
}

fn refused(expected: ExpectedVersion, error: AppendError) -> WriteError {
    let new = expected == ExpectedVersion::NoStream;
    match error {
        AppendError::VersionConflict { .. } | AppendError::NotFound if new => WriteError::IdTaken,
        AppendError::VersionConflict { .. } => WriteError::Stale,
        other => failed(other).into(),
    }
}

impl<K: EntryKind> EntryRepository for MemoryEntries<K> {
    type Kind = K;

    async fn by_id(&self, entry_id: EntryId) -> Result<Option<EntryProfile<K>>, PortError> {
        let key = self
            .registered()
            .iter()
            .find(|key| key.entry_id() == entry_id)
            .copied();
        match key {
            Some(key) => self.folded(key).await,
            None => Ok(None),
        }
    }

    async fn write(&self, change: EntryChange<K>) -> Result<(), WriteError> {
        let key = change.key();
        let events = NonEmpty::new(change.event().clone());
        let write = StreamWrite::new(change.expected(), events, change.context());
        let stream = StreamRef::new(key.owner(), key.entry_id());
        let appended = self.events.append(stream, write).await;
        appended.map_err(|error| refused(change.expected(), error))?;
        let voided = matches!(change.event(), EntryEvent::Voided);
        let since = voided.then(|| (key.entry_id(), change.context().occurred_at()));
        self.voided().extend(since);
        let new = change.expected() == ExpectedVersion::NoStream;
        new.then(|| self.registered().push(key));
        Ok(())
    }
}

impl<K: EntryKind> MemoryEntries<K> {
    /// Every entry of `owner`, voided or not.
    pub(super) async fn all(&self, owner: UserId) -> Result<Vec<EntryProfile<K>>, PortError> {
        let mut keys = self.registered().clone();
        keys.retain(|key| key.owner() == owner);
        profiles(self, keys).await
    }
}

async fn charges_of(
    entries: &MemoryExpenses,
    purchases: Vec<EntryProfile<ExpenseKind>>,
) -> Result<Vec<CardCharge>, PortError> {
    let mut charges = Vec::new();
    for purchase in purchases {
        let stream = entries.refunds(purchase.key()).await?;
        let counting = stream.refunds().active().cloned().collect();
        charges.push(CardCharge::new(purchase, counting));
    }
    Ok(charges)
}

impl CardCharges for MemoryExpenses {
    async fn purchases(&self, query: CardQuery) -> Result<Vec<CardCharge>, PortError> {
        let mut found = self.all(query.owner()).await?;
        found.retain(|profile| charge(profile, query).is_some());
        found.sort_by(newest_first);
        charges_of(self, found).await
    }

    async fn charged(&self, query: CardQuery) -> Result<Money, PortError> {
        let found = self.purchases(query).await?;
        let mut amounts = found.iter().filter_map(|held| net(held, query));
        let sum = amounts.try_fold(0_i64, i64::checked_add);
        let sum = sum.ok_or_else(|| failed("the sum is out of range"))?;
        Ok(Money::new(sum, query.currency()))
    }
}

fn net(held: &CardCharge, query: CardQuery) -> Option<i64> {
    let charged = charge(held.purchase(), query)?;
    let mut refunds = held.refunds().iter();
    refunds.try_fold(charged, |left, refund| {
        let amount = refund.registration().details().amount().money();
        left.checked_sub(amount.minor_units())
    })
}

impl<K: EntryKind> RefundRepository for MemoryEntries<K> {
    async fn refunds(&self, purchase: EntryKey) -> Result<RefundStream, PortError> {
        self.refunds.stream_of(purchase).await
    }

    fn purchase_of(
        &self,
        refund_id: RefundId,
    ) -> impl Future<Output = Result<Option<EntryKey>, PortError>> + Send {
        ready(Ok(self.refunds.purchase_of(refund_id)))
    }

    async fn record(&self, change: RefundChange) -> Result<(), WriteError> {
        self.refunds.record(change).await
    }
}

/// The order of a statement: the latest date first, then the latest id.
fn newest_first(one: &EntryProfile<ExpenseKind>, other: &EntryProfile<ExpenseKind>) -> Ordering {
    let date = |found: &EntryProfile<ExpenseKind>| found.entry().details().posting().date();
    let later = date(other).cmp(&date(one));
    later.then_with(|| other.key().entry_id().cmp(&one.key().entry_id()))
}

/// What `profile` adds to the sum of `query`.
fn charge(profile: &EntryProfile<ExpenseKind>, query: CardQuery) -> Option<i64> {
    let entry = profile.entry();
    let posting = entry.details().posting();
    let money = posting.amount().money();
    let counts = entry.state() == EntryState::Active
        && posting.paid_from().card() == Some(query.card())
        && money.currency() == query.currency();
    counts.then(|| money.minor_units())
}

impl<K: EntryKind> AccountFlows for MemoryEntries<K> {
    async fn net(&self, query: FlowQuery) -> Result<Money, PortError> {
        let mut keys = self.registered().clone();
        keys.retain(|key| key.owner() == query.owner());
        summed(self, keys, query).await
    }
}
