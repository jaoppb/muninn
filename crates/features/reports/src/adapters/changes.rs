//! What the events of the other slices mean to a report. Both adapters read them through this.

use muninn_accounts::events::{Opening as RecordedOpening, TransferDetails};
use muninn_cards::events::Payment;
use muninn_core::Uuid;
use muninn_core::calendar::CalendarDate;
use muninn_core::money::{InstallmentPlan, Money};
use muninn_entries::events::{CounterpartyId, EntryDetails, EntryEvent, EntryKind, PaidFrom};

use crate::domain::{AccountId, CardId, Opening, TagId};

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
    Account(AccountId),
    Card(Carded),
}

fn holder(paid_from: PaidFrom, plan: InstallmentPlan) -> Holder {
    match paid_from {
        PaidFrom::Account(account) => Holder::Account(AccountId::from(Uuid::from(account))),
        PaidFrom::CreditCard(card) => {
            Holder::Card(Carded::new(CardId::from(Uuid::from(card)), plan))
        }
    }
}

/// The values of an entry that a report needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Posted {
    holder: Holder,
    /// Above zero for income, below it for an expense.
    signed: Money,
    date: CalendarDate,
    tags: Vec<TagId>,
}

impl Posted {
    /// `signed` held by `holder` on `date`, without tags.
    pub(super) const fn new(holder: Holder, signed: Money, date: CalendarDate) -> Self {
        Self {
            holder,
            signed,
            date,
            tags: Vec::new(),
        }
    }

    pub(super) fn tagged(mut self, tags: Vec<TagId>) -> Self {
        self.tags = tags;
        self
    }

    pub(super) const fn account(&self) -> Option<AccountId> {
        match self.holder {
            Holder::Account(account) => Some(account),
            Holder::Card(_) => None,
        }
    }

    pub(super) const fn card(&self) -> Option<Carded> {
        match self.holder {
            Holder::Card(carded) => Some(carded),
            Holder::Account(_) => None,
        }
    }

    pub(super) const fn signed(&self) -> Money {
        self.signed
    }

    pub(super) const fn date(&self) -> CalendarDate {
        self.date
    }

    /// The billed installments of a card purchase, as amounts above zero; none on an account.
    pub(super) fn installments(&self) -> Vec<Money> {
        let billed = self.signed.minor_units().saturating_neg();
        let billed = Money::new(billed, self.signed.currency());
        self.card()
            .map_or_else(Vec::new, |carded| carded.plan().parts(billed))
    }

    pub(super) fn tags(&self) -> &[TagId] {
        &self.tags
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
    let holder = holder(posting.paid_from(), posting.plan());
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
            Holder::Account(account),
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
    Posted::new(Holder::Account(account), signed, payment.funding().date())
}
