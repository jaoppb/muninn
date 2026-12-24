//! The in-memory fake of [`MonthViews`]: it keeps what the events said and adds it up on each
//! query.

mod facts;

use std::collections::HashMap;
use std::future::{Future, ready};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use muninn_accounts::events::{AccountDetails, AccountEvent, TransferEvent, TransferId};
use muninn_cards::events::{CardEvent, CreditCardId, CycleChange, LedgerEvent, PaymentId};
use muninn_core::calendar::CalendarDate;
use muninn_core::ids::UserId;
use muninn_entries::events::{CounterpartyId, EntryEvent, EntryId, EntryKind, ItemEvent};

use super::changes::{EntryChange, Posted, entry_change, legs, opening, paid};
use super::due::CardDays;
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

/// A card's days, by its owner.
#[derive(Debug)]
struct HeldCard {
    owner: UserId,
    days: CardDays,
}

/// What moves a balance and no total. A voided one is gone.
#[derive(Debug, Default)]
struct Moves {
    transfers: HashMap<TransferId, HeldTransfer>,
    payments: HashMap<PaymentRef, HeldPayment>,
}

#[derive(Debug, Default)]
struct Held {
    accounts: HashMap<AccountId, HeldAccount>,
    tags: HashMap<TagId, HeldTag>,
    /// A voided entry is gone.
    entries: HashMap<EntryRef, HeldEntry>,
    moves: Moves,
    cards: HashMap<CreditCardId, HeldCard>,
}

/// Months in memory. Clones share them. It takes the events the other slices record.
#[derive(Debug, Clone, Default)]
pub struct MemoryMonths(Arc<Mutex<Held>>);

fn renamed(label: &Label, name: &str) -> Label {
    label.clone().renamed(Title::new(name))
}

fn standing(label: &Label, standing: Standing) -> Label {
    label.clone().standing_as(standing)
}

fn opened(owner: UserId, details: &AccountDetails) -> HeldAccount {
    HeldAccount {
        owner,
        label: Label::new(Title::new(details.name().as_str()), Standing::Active)
            .drawn(details.icon()),
        opening: opening(details.opening()),
    }
}

/// Takes any event of an open account but its opening.
fn changed(account: &mut HeldAccount, event: &AccountEvent) {
    match event {
        AccountEvent::Renamed(name) => account.label = renamed(&account.label, name.as_str()),
        AccountEvent::OpeningCorrected(found) => account.opening = opening(*found),
        AccountEvent::Archived => account.label = standing(&account.label, Standing::Archived),
        AccountEvent::IconChanged(icon) => account.label = account.label.clone().drawn(*icon),
        AccountEvent::Opened(_) => {}
    }
}

fn relabelled(label: &Label, event: &ItemEvent) -> Label {
    match event {
        ItemEvent::Renamed(name) => renamed(label, name.as_str()),
        ItemEvent::Archived => standing(label, Standing::Archived),
        ItemEvent::Unarchived => standing(label, Standing::Active),
        ItemEvent::IconChanged(icon) => label.clone().drawn(*icon),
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
    if let ItemEvent::Created(created) = event {
        let title = Title::new(created.name().as_str());
        let label = Label::new(title, Standing::Active).drawn(created.icon());
        let owner = stream.owner;
        held.tags.insert(tag_id, HeldTag { owner, label });
        return;
    }
    let found = held.tags.get_mut(&tag_id);
    let _ = found.map(|tag| tag.label = relabelled(&tag.label, event));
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

fn take_ledger(held: &mut Held, stream: Stream<CreditCardId>, event: &LedgerEvent) {
    let (card_id, owner) = (stream.id_in_slice, stream.owner);
    let keyed = |payment_id| PaymentRef {
        card_id,
        payment_id,
    };
    match event {
        LedgerEvent::PaymentRecorded(payment) => {
            let posted = paid(payment);
            let key = keyed(payment.payment_id());
            held.moves
                .payments
                .insert(key, HeldPayment { owner, posted });
        }
        LedgerEvent::PaymentVoided(payment_id) => {
            held.moves.payments.remove(&keyed(*payment_id));
        }
        LedgerEvent::DueDateChanged(change) => {
            let found = held.cards.get_mut(&card_id);
            let _ = found.map(|card| card.days.set_due(change.closing(), change.due()));
        }
    }
}

fn take_card(held: &mut Held, stream: Stream<CreditCardId>, change: (CalendarDate, &CardEvent)) {
    let (set_on, event) = change;
    let (CardEvent::Registered(details) | CardEvent::Edited(details)) = event else {
        return;
    };
    let card = held.cards.entry(stream.id_in_slice);
    let card = card.or_insert_with(|| HeldCard {
        owner: stream.owner,
        days: CardDays::default(),
    });
    card.days.change(CycleChange::new(set_on, details.cycle()));
}

impl MemoryMonths {
    /// Takes an event of a card's statements.
    pub fn ledger(&self, stream: Stream<CreditCardId>, event: &LedgerEvent) {
        take_ledger(&mut self.held(), stream, event);
    }

    /// Takes an event of a card that happened on `day`.
    pub fn card(&self, stream: Stream<CreditCardId>, day: CalendarDate, event: &CardEvent) {
        take_card(&mut self.held(), stream, (day, event));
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
