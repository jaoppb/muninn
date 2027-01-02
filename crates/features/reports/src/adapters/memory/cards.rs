//! The cards, their days and ledgers, and the interest tags, as their events left them.

use std::collections::HashMap;

use muninn_cards::events::{
    CardDetails, CardEvent, CreditCardId, CycleChange, DueDate, LedgerEvent,
};
use muninn_core::calendar::{CalendarDate, Instant};
use muninn_core::color::Color;
use muninn_core::icon::Icon;
use muninn_core::ids::UserId;
use muninn_entries::events::InterestEvent;

use super::{Held, HeldPayment, MemoryMonths, PaymentRef, Stream};
use crate::adapters::changes::paid;
use crate::adapters::due::CardDays;
use crate::domain::{Bank, BankId, Card, CardId, Issued, Label, Standing, TagId, Title};

/// A card and its days, by its owner.
#[derive(Debug)]
pub(super) struct HeldCard {
    owner: UserId,
    days: CardDays,
    card: Card,
}

impl HeldCard {
    pub(super) const fn owner(&self) -> UserId {
        self.owner
    }

    pub(super) const fn days(&self) -> &CardDays {
        &self.days
    }

    pub(super) const fn card(&self) -> &Card {
        &self.card
    }

    pub(super) fn set_due(&mut self, change: DueDate) {
        self.days.set_due(change.closing(), change.due());
    }

    /// Moves the card to `bank`.
    fn moved(&mut self, bank: Bank) {
        let issued = Issued::new(self.card.currency(), bank);
        self.card = Card::new(self.card.card_id(), self.card.label().clone(), issued);
    }

    fn relabel(&mut self, label: Label) {
        let issued = Issued::new(self.card.currency(), self.card.bank().clone());
        self.card = Card::new(self.card.card_id(), label, issued);
    }

    fn archive(&mut self, happened: Instant) {
        let label = self
            .card
            .label()
            .clone()
            .standing_as(Standing::Archived(happened));
        self.relabel(label);
    }

    fn redraw(&mut self, icon: Option<Icon>) {
        let label = self.card.label().clone().drawn(icon);
        self.relabel(label);
    }

    fn retint(&mut self, color: Option<Color>) {
        let label = self.card.label().clone().tinted(color);
        self.relabel(label);
    }

    fn take(&mut self, details: &CardDetails, day: CalendarDate) {
        let title = Title::new(details.name().as_str());
        let label = self.card.label().clone().renamed(title);
        let currency = details.limit().money().currency();
        let issued = Issued::new(currency, self.card.bank().clone());
        self.card = Card::new(self.card.card_id(), label, issued);
        self.days.change(CycleChange::new(day, details.cycle()));
    }
}

fn named(card_id: CardId, details: &CardDetails, bank: Bank) -> Card {
    let label = Label::new(Title::new(details.name().as_str()), Standing::Active);
    let issued = Issued::new(details.limit().money().currency(), bank);
    Card::new(card_id, label, issued)
}

/// One event of one card's ledger.
#[derive(Debug)]
struct Recorded {
    owner: UserId,
    card_id: CreditCardId,
    event: LedgerEvent,
}

#[derive(Debug, Default)]
pub(super) struct Cards {
    held: HashMap<CreditCardId, HeldCard>,
    ledgers: Vec<Recorded>,
    interest: HashMap<UserId, TagId>,
}

/// The banks as their events left them, by their id.
pub(super) type Banks = HashMap<BankId, Bank>;

impl Cards {
    pub(super) fn get(&self, card_id: CreditCardId) -> Option<&HeldCard> {
        self.held.get(&card_id)
    }

    pub(super) fn rebank(&mut self, bank: &Bank) {
        let cards = self.held.values_mut();
        let held = cards.filter(|card| card.card.bank().bank_id() == bank.bank_id());
        held.for_each(|card| card.moved(bank.clone()));
    }

    pub(super) fn owned_by(&self, owner: UserId) -> impl Iterator<Item = &CreditCardId> {
        let held = self.held.iter();
        held.filter(move |found| found.1.owner == owner)
            .map(|found| found.0)
    }

    pub(super) fn events_of(&self, owner: UserId, card_id: CreditCardId) -> Vec<LedgerEvent> {
        let ledgers = self.ledgers.iter();
        let own = ledgers.filter(move |found| found.owner == owner && found.card_id == card_id);
        own.map(|found| found.event).collect()
    }

    fn note(&mut self, stream: Stream<CreditCardId>, event: &LedgerEvent) {
        self.ledgers.push(Recorded {
            owner: stream.owner,
            card_id: stream.id_in_slice,
            event: *event,
        });
    }

    pub(super) fn interest_of(&self, owner: UserId) -> Option<TagId> {
        self.interest.get(&owner).copied()
    }
}

/// An event of a card and the day it happened.
#[derive(Debug, Clone, Copy)]
pub struct Dated<'event> {
    day: CalendarDate,
    event: &'event CardEvent,
}

impl<'event> Dated<'event> {
    /// `event`, which happened on `day`.
    #[must_use]
    pub const fn new(day: CalendarDate, event: &'event CardEvent) -> Self {
        Self { day, event }
    }
}

fn opened(stream: Stream<CreditCardId>, details: &CardDetails, bank: Bank) -> HeldCard {
    let card_id = CardId::from(muninn_core::Uuid::from(stream.id_in_slice));
    HeldCard {
        owner: stream.owner,
        days: CardDays::default(),
        card: named(card_id, details, bank),
    }
}

/// Registers or edits the card, whose bank was told before it.
fn take_values(held: &mut Held, stream: Stream<CreditCardId>, dated: Dated<'_>) {
    let mut day = dated.day;
    let details = match dated.event {
        CardEvent::Registered(registration) => registration.details(),
        CardEvent::Edited(revision) => {
            day = revision.stated_day().unwrap_or(day);
            revision.details()
        }
        CardEvent::Archived
        | CardEvent::IconChanged(_)
        | CardEvent::ColorChanged(_)
        | CardEvent::InstallmentRefundChanged(_) => return,
    };
    let bank_id = BankId::from(muninn_core::Uuid::from(details.bank().bank_id()));
    let Some(bank) = held.moves.banks.get(&bank_id) else {
        return;
    };
    let found = held.moves.cards.held.entry(stream.id_in_slice);
    let card = found.or_insert_with(|| opened(stream, details, bank.clone()));
    card.take(details, day);
    card.moved(bank.clone());
}

pub(super) fn take_card(held: &mut Held, stream: Stream<CreditCardId>, dated: Dated<'_>) {
    take_values(held, stream, dated);
    let Some(card) = held.moves.cards.held.get_mut(&stream.id_in_slice) else {
        return;
    };
    match dated.event {
        CardEvent::Registered(registration) => {
            card.redraw(registration.icon());
            card.retint(registration.color());
        }
        CardEvent::Archived => card.archive(stream.happened),
        CardEvent::IconChanged(icon) => card.redraw(*icon),
        CardEvent::ColorChanged(color) => card.retint(*color),
        CardEvent::Edited(_) | CardEvent::InstallmentRefundChanged(_) => {}
    }
}

pub(super) fn take_ledger(held: &mut Held, stream: Stream<CreditCardId>, event: &LedgerEvent) {
    let (card_id, owner) = (stream.id_in_slice, stream.owner);
    held.moves.cards.note(stream, event);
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
            let found = held.moves.cards.held.get_mut(&card_id);
            let _ = found.map(|card| card.set_due(*change));
        }
    }
}

impl MemoryMonths {
    /// Takes the choice of the tag `owner`'s interest counts in.
    pub fn interest(&self, owner: UserId, event: InterestEvent) {
        let InterestEvent::TagChosen(tag) = event;
        let tag = TagId::from(muninn_core::Uuid::from(tag));
        self.held().moves.cards.interest.insert(owner, tag);
    }
}
