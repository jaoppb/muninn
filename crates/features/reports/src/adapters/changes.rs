//! What the events of the other slices mean to a report. Both adapters read them through this.

use muninn_accounts::events::{Opening as RecordedOpening, TransferDetails};
use muninn_cards::events::Payment;
use muninn_core::Uuid;
use muninn_core::calendar::CalendarDate;
use muninn_core::money::Money;
use muninn_entries::events::{CounterpartyId, EntryDetails, EntryEvent, EntryKind};

use crate::domain::{AccountId, Opening, TagId};

/// The values of an entry that a report needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Posted {
    /// None for a purchase on a card, which moves no account.
    account: Option<AccountId>,
    /// Above zero for income, below it for an expense.
    signed: Money,
    date: CalendarDate,
    tags: Vec<TagId>,
}

impl Posted {
    /// `signed` on `account` on `date`, without tags.
    pub(super) const fn new(account: Option<AccountId>, signed: Money, date: CalendarDate) -> Self {
        Self {
            account,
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
        self.account
    }

    pub(super) const fn signed(&self) -> Money {
        self.signed
    }

    pub(super) const fn date(&self) -> CalendarDate {
        self.date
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
    let account = posting.paid_from().account();
    let account = account.map(|found| AccountId::from(Uuid::from(found)));
    let signed = Money::new(signed, money.currency());
    let tags = tags.map(|tag| TagId::from(Uuid::from(tag)));
    Posted::new(account, signed, posting.date()).tagged(tags.collect())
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
            Some(account),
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
    Posted::new(Some(account), signed, payment.funding().date())
}
