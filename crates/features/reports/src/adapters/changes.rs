//! What the events of the other slices mean to a report. Both adapters read them through this.

use muninn_accounts::events::{Opening as RecordedOpening, TransferDetails};
use muninn_cards::events::Payment;
use muninn_core::Uuid;
use muninn_core::money::{InstallmentPlan, Money};
use muninn_entries::events::{
    CounterpartyId, EntryDetails, EntryEvent, EntryKind, PaidFrom, PaymentMethod,
};

pub(super) use super::posted::{Posted, RefundChange, refund_change};
use crate::domain::{AccountId, CardId, Method, Opening, TagId};

/// A purchase on a card and its installments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Carded {
    card: CardId,
    plan: InstallmentPlan,
}

impl Carded {
    pub(super) const fn new(card: CardId, plan: InstallmentPlan) -> Self {
        Self { card, plan }
    }

    pub(super) const fn card(self) -> CardId {
        self.card
    }

    pub(super) const fn plan(self) -> InstallmentPlan {
        self.plan
    }
}

/// What a movement is on. A purchase on a card moves no account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Holder {
    /// A bank account, and how it was paid.
    Account(AccountId, Method),
    Card(Carded),
}

const fn method(found: Option<PaymentMethod>) -> Method {
    match found {
        Some(PaymentMethod::Pix) => Method::Pix,
        Some(PaymentMethod::Boleto(_)) => Method::Boleto,
        Some(PaymentMethod::Debit) => Method::Debit,
        Some(PaymentMethod::Cash) => Method::Cash,
        Some(PaymentMethod::Ted) => Method::Ted,
        // Only an income takes payroll, and no block of a month reads how an income was paid.
        Some(PaymentMethod::Payroll) | None => Method::Unstated,
    }
}

/// How an entry was paid: from what, by which method, in how many installments.
struct Paying {
    paid_from: PaidFrom,
    method: Option<PaymentMethod>,
    plan: InstallmentPlan,
}

fn holder(paying: &Paying) -> Holder {
    match paying.paid_from {
        PaidFrom::Account(account) => {
            let account = AccountId::from(Uuid::from(account));
            Holder::Account(account, method(paying.method))
        }
        PaidFrom::CreditCard(card) => {
            let card = CardId::from(Uuid::from(card));
            Holder::Card(Carded::new(card, paying.plan))
        }
    }
}

/// What an entry event does.
pub(super) enum EntryChange {
    /// The entry now has these values.
    Put(Posted),
    /// It counts nowhere.
    Void,
}

fn posted<K: EntryKind>(details: &EntryDetails<K>) -> Posted
where
    CounterpartyId<K>: Copy,
{
    let (posting, description) = (details.posting(), details.description());
    let money = posting.amount().money();
    let signed = K::FLOW.signed(money.minor_units());
    let tags = description.tags().iter();
    let holder = holder(&Paying {
        paid_from: posting.paid_from(),
        method: description.method(),
        plan: posting.plan(),
    });
    let signed = Money::new(signed, money.currency());
    let tags = tags.map(|tag| TagId::from(Uuid::from(tag)));
    Posted::new(holder, signed, posting.date()).tagged(tags.collect())
}

pub(super) fn entry_change<K: EntryKind>(event: &EntryEvent<K>) -> EntryChange
where
    CounterpartyId<K>: Copy,
{
    match event {
        EntryEvent::Registered(details) | EntryEvent::Amended(details) => {
            EntryChange::Put(posted(details))
        }
        EntryEvent::Voided => EntryChange::Void,
    }
}

pub(super) const fn opening(recorded: RecordedOpening) -> Opening {
    Opening::new(recorded.balance(), recorded.date())
}

/// What a transfer moved, as the two accounts see it: out of the source, into the destination.
pub(super) fn legs(details: &TransferDetails) -> [Posted; 2] {
    let movement = details.movement();
    let money = movement.amount().money();
    let leg = |account: muninn_accounts::events::BankAccountId, signed: i64| {
        let account = AccountId::from(Uuid::from(account));
        Posted::new(
            Holder::Account(account, Method::Unstated),
            Money::new(signed, money.currency()),
            movement.date(),
        )
    };
    let route = movement.route();
    let out = money.minor_units().saturating_neg();
    [
        leg(route.source(), out),
        leg(route.destination(), money.minor_units()),
    ]
}

/// What a statement payment moved: out of its account, in no total.
pub(super) fn paid(payment: &Payment) -> Posted {
    let account = AccountId::from(Uuid::from(payment.funding().account()));
    let money = payment.settlement().amount();
    let out = money.minor_units().saturating_neg();
    let signed = Money::new(out, money.currency());
    let holder = Holder::Account(account, Method::Unstated);
    Posted::new(holder, signed, payment.funding().date())
}
