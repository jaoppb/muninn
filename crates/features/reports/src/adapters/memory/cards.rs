//! The days of each card, as its events left them.

use muninn_cards::events::{CardEvent, CreditCardId, CycleChange, DueDate, LedgerEvent};
use muninn_core::calendar::CalendarDate;
use muninn_core::ids::UserId;

use super::{Held, HeldPayment, PaymentRef, Stream};
use crate::adapters::changes::paid;
use crate::adapters::due::CardDays;

/// A card's days, by its owner.
#[derive(Debug)]
pub(super) struct HeldCard {
    owner: UserId,
    days: CardDays,
}

impl HeldCard {
    pub(super) const fn owner(&self) -> UserId {
        self.owner
    }

    pub(super) const fn days(&self) -> &CardDays {
        &self.days
    }

    pub(super) fn set_due(&mut self, change: DueDate) {
        self.days.set_due(change.closing(), change.due());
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

pub(super) fn take_card(held: &mut Held, stream: Stream<CreditCardId>, dated: Dated<'_>) {
    let (CardEvent::Registered(details) | CardEvent::Edited(details)) = dated.event else {
        return;
    };
    let card = held.moves.cards.entry(stream.id_in_slice);
    let card = card.or_insert_with(|| HeldCard {
        owner: stream.owner,
        days: CardDays::default(),
    });
    card.days
        .change(CycleChange::new(dated.day, details.cycle()));
}

pub(super) fn take_ledger(held: &mut Held, stream: Stream<CreditCardId>, event: &LedgerEvent) {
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
            let found = held.moves.cards.get_mut(&card_id);
            let _ = found.map(|card| card.set_due(*change));
        }
    }
}
