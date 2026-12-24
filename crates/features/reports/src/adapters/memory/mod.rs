//! The in-memory fake of [`MonthViews`]: it keeps what the events said and adds it up on each
//! query.

mod banks;
mod cards;
mod details;
mod facts;
mod labels;

pub use cards::Dated;
use muninn_core::calendar::Instant;
use std::collections::HashMap;
use std::future::{Future, ready};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use muninn_accounts::events::{AccountDetails, AccountEvent, TransferEvent, TransferId};
use muninn_banks::events::{BankEvent, BankId as SavedBankId};
use muninn_cards::events::{CreditCardId, LedgerEvent, PaymentId};
use muninn_core::ids::UserId;
use muninn_entries::events::{
    CounterpartyId, EntryEvent, EntryId, EntryKind, ExpenseKind, ItemEvent, RefundEvent,
};

use self::banks::take_bank;
use self::cards::{Banks, Cards, take_card, take_ledger};
use self::labels::{changed, relabelled};
use super::changes::{EntryChange, Posted, entry_change, legs, opening, refund_change};
use crate::application::{MonthQuery, MonthViews, PortError};
use crate::domain::{AccountId, Label, MonthFacts, Opening, Standing, TagId, Title};

/// Whose stream an event is of, and which one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stream<I> {
    owner: UserId,
    id_in_slice: I,
    happened: Instant,
}

impl<I: Copy> Stream<I> {
    /// The stream `id_in_slice` of `owner`.
    #[must_use]
    pub const fn new(owner: UserId, id_in_slice: I) -> Self {
        Self {
            owner,
            id_in_slice,
            happened: Instant::from_unix_millis(0),
        }
    }

    /// The same, for an event that `happened` then, which dates an archiving.
    #[must_use]
    pub const fn dated(mut self, happened: Instant) -> Self {
        self.happened = happened;
        self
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

#[derive(Debug)]
struct HeldTransfer {
    owner: UserId,
    legs: [Posted; 2],
}

/// A payment id is unique within its card only.
#[derive(Debug, PartialEq, Eq, Hash)]
struct PaymentRef {
    card_id: CreditCardId,
    payment_id: PaymentId,
}

#[derive(Debug)]
struct HeldPayment {
    owner: UserId,
    posted: Posted,
}

/// What moves a balance and no total, a voided one being gone, and the days of each card.
#[derive(Debug, Default)]
struct Moves {
    transfers: HashMap<TransferId, HeldTransfer>,
    payments: HashMap<PaymentRef, HeldPayment>,
    cards: Cards,
    banks: Banks,
}

#[derive(Debug, Default)]
struct Held {
    accounts: HashMap<AccountId, HeldAccount>,
    tags: HashMap<TagId, HeldTag>,
    /// A voided entry is gone.
    entries: HashMap<EntryRef, HeldEntry>,
    moves: Moves,
}

/// Months in memory. Clones share them. It takes the events the other slices record.
#[derive(Debug, Clone, Default)]
pub struct MemoryMonths(Arc<Mutex<Held>>);

fn opened(owner: UserId, details: &AccountDetails) -> HeldAccount {
    HeldAccount {
        owner,
        label: Label::new(Title::new(details.name().as_str()), Standing::Active)
            .drawn(details.icon())
            .tinted(details.color()),
        opening: opening(details.opening()),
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
    let _ = found.map(|account| changed(account, event, stream.happened));
}

fn take_tag(held: &mut Held, stream: Stream<TagId>, event: &ItemEvent) {
    let tag_id = stream.id_in_slice;
    if let ItemEvent::Created(created) = event {
        let title = Title::new(created.name().as_str());
        let label = Label::new(title, Standing::Active)
            .drawn(created.icon())
            .tinted(created.color());
        let owner = stream.owner;
        held.tags.insert(tag_id, HeldTag { owner, label });
        return;
    }
    let found = held.tags.get_mut(&tag_id);
    let _ = found.map(|tag| tag.label = relabelled(&tag.label, event, stream.happened));
}

fn take_transfer(held: &mut Held, stream: Stream<TransferId>, event: &TransferEvent) {
    let (transfer_id, owner) = (stream.id_in_slice, stream.owner);
    let details = match event {
        TransferEvent::Registered(details) | TransferEvent::Amended(details) => details,
        TransferEvent::Voided => {
            held.moves.transfers.remove(&transfer_id);
            return;
        }
    };
    let legs = legs(details);
    held.moves
        .transfers
        .insert(transfer_id, HeldTransfer { owner, legs });
}

impl MemoryMonths {
    /// Takes an event of a card's statements.
    pub fn ledger(&self, stream: Stream<CreditCardId>, event: &LedgerEvent) {
        take_ledger(&mut self.held(), stream, event);
    }

    /// Takes an event of a bank.
    pub fn bank(&self, stream: Stream<SavedBankId>, event: &BankEvent) {
        take_bank(&mut self.held(), stream, event);
    }

    /// Takes an event of a card.
    pub fn card(&self, stream: Stream<CreditCardId>, dated: Dated<'_>) {
        take_card(&mut self.held(), stream, dated);
    }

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

    /// Takes an event of a transfer.
    pub fn transfer(&self, stream: Stream<TransferId>, event: &TransferEvent) {
        take_transfer(&mut self.held(), stream, event);
    }

    /// Takes an event of the refunds of the expense `stream` names.
    pub fn refund(&self, stream: Stream<EntryId>, event: &RefundEvent) {
        let key = EntryRef {
            stream_type: ExpenseKind::STREAM_TYPE,
            entry_id: stream.id_in_slice.into(),
        };
        if let Some(entry) = self.held().entries.get_mut(&key) {
            entry.posted.take_refund(refund_change(event));
        }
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
            EntryChange::Put(posted) => {
                let kept = held.entries.get(&key);
                let kept = kept.map_or_else(Vec::new, |entry| entry.posted.refunds().to_vec());
                let posted = posted.refunded(kept);
                held.entries.insert(key, HeldEntry { owner, posted })
            }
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
