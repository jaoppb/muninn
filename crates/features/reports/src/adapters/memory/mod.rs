//! The in-memory fake of [`MonthViews`]: it keeps what the events said and adds it up on each
//! query.

mod facts;

use std::collections::HashMap;
use std::future::{Future, ready};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use muninn_accounts::events::{AccountDetails, AccountEvent};
use muninn_core::ids::UserId;
use muninn_entries::events::{CounterpartyId, EntryEvent, EntryId, EntryKind, ItemEvent};

use super::changes::{EntryChange, Posted, entry_change, opening};
use crate::application::{MonthQuery, MonthViews, PortError};
use crate::domain::{AccountId, Label, MonthFacts, Opening, Standing, TagId, Title};

/// Whose stream an event is of, and which one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stream<I> {
    owner: UserId,
    id_in_slice: I,
}

impl<I: Copy> Stream<I> {
    /// The stream `id_in_slice` of `owner`.
    #[must_use]
    pub const fn new(owner: UserId, id_in_slice: I) -> Self {
        Self { owner, id_in_slice }
    }
}

/// An account as its events left it.
#[derive(Debug, Clone)]
struct HeldAccount {
    owner: UserId,
    label: Label,
    opening: Opening,
}

#[derive(Debug)]
struct HeldTag {
    owner: UserId,
    label: Label,
}

#[derive(Debug)]
struct HeldEntry {
    owner: UserId,
    posted: Posted,
}

/// An entry id is unique within its stream type only.
#[derive(Debug, PartialEq, Eq, Hash)]
struct EntryRef {
    stream_type: &'static str,
    entry_id: muninn_core::Uuid,
}

#[derive(Debug, Default)]
struct Held {
    accounts: HashMap<AccountId, HeldAccount>,
    tags: HashMap<TagId, HeldTag>,
    /// A voided entry is gone.
    entries: HashMap<EntryRef, HeldEntry>,
}

/// Months in memory. Clones share them. It takes the events the other slices record.
#[derive(Debug, Clone, Default)]
pub struct MemoryMonths(Arc<Mutex<Held>>);

fn renamed(label: &Label, name: &str) -> Label {
    Label::new(Title::new(name), label.standing())
}

fn standing(label: &Label, standing: Standing) -> Label {
    Label::new(label.title().clone(), standing)
}

fn opened(owner: UserId, details: &AccountDetails) -> HeldAccount {
    HeldAccount {
        owner,
        label: Label::new(Title::new(details.name().as_str()), Standing::Active),
        opening: opening(details.opening()),
    }
}

/// Takes any event of an open account but its opening.
fn changed(account: &mut HeldAccount, event: &AccountEvent) {
    match event {
        AccountEvent::Renamed(name) => account.label = renamed(&account.label, name.as_str()),
        AccountEvent::OpeningCorrected(found) => account.opening = opening(*found),
        AccountEvent::Archived => account.label = standing(&account.label, Standing::Archived),
        AccountEvent::Opened(_) => {}
    }
}

fn relabelled(label: &Label, event: &ItemEvent) -> Label {
    match event {
        ItemEvent::Renamed(name) => renamed(label, name.as_str()),
        ItemEvent::Archived => standing(label, Standing::Archived),
        ItemEvent::Unarchived => standing(label, Standing::Active),
        ItemEvent::Created(_) => label.clone(),
    }
}

fn take_account(held: &mut Held, stream: Stream<AccountId>, event: &AccountEvent) {
    let account_id = stream.id_in_slice;
    if let AccountEvent::Opened(details) = event {
        held.accounts
            .insert(account_id, opened(stream.owner, details));
        return;
    }
    let found = held.accounts.get_mut(&account_id);
    let _ = found.map(|account| changed(account, event));
}

fn take_tag(held: &mut Held, stream: Stream<TagId>, event: &ItemEvent) {
    let tag_id = stream.id_in_slice;
    if let ItemEvent::Created(name) = event {
        let label = Label::new(Title::new(name.as_str()), Standing::Active);
        let owner = stream.owner;
        held.tags.insert(tag_id, HeldTag { owner, label });
        return;
    }
    let found = held.tags.get_mut(&tag_id);
    let _ = found.map(|tag| tag.label = relabelled(&tag.label, event));
}

impl MemoryMonths {
    fn held(&self) -> MutexGuard<'_, Held> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Takes an event of an account.
    pub fn account(&self, stream: Stream<AccountId>, event: &AccountEvent) {
        take_account(&mut self.held(), stream, event);
    }

    /// Takes an event of a tag.
    pub fn tag(&self, stream: Stream<TagId>, event: &ItemEvent) {
        take_tag(&mut self.held(), stream, event);
    }

    /// Takes an event of an entry.
    pub fn entry<K: EntryKind>(&self, stream: Stream<EntryId>, event: &EntryEvent<K>)
    where
        CounterpartyId<K>: Copy,
    {
        let key = EntryRef {
            stream_type: K::STREAM_TYPE,
            entry_id: stream.id_in_slice.into(),
        };
        let owner = stream.owner;
        let mut held = self.held();
        match entry_change(event) {
            EntryChange::Put(posted) => held.entries.insert(key, HeldEntry { owner, posted }),
            EntryChange::Void => held.entries.remove(&key),
        };
    }
}

impl MonthViews for MemoryMonths {
    fn facts(
        &self,
        query: MonthQuery,
    ) -> impl Future<Output = Result<MonthFacts, PortError>> + Send {
        ready(facts::of_month(&self.held(), query))
    }
}
