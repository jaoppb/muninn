//! What the events of the other slices mean to a report. Both adapters read them through this.

use muninn_accounts::events::{Opening as RecordedOpening, TransferDetails};
use muninn_cards::events::{Billable, Payment, RefundRef, Refunding};
use muninn_core::Uuid;
use muninn_core::calendar::CalendarDate;
use muninn_core::money::{InstallmentPlan, Money};
use muninn_entries::events::{
    CounterpartyId, EntryDetails, EntryEvent, EntryKind, PaidFrom, PaymentMethod, RefundDetails,
    RefundEvent, RefundId,
};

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
        None => Method::Unstated,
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

/// How much an entry is and when.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Value {
    /// Above zero for income, below it for an expense.
    signed: Money,
    date: CalendarDate,
}

/// The values of an entry that a report needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Posted {
    holder: Holder,
    value: Value,
    tags: Vec<TagId>,
    /// The refunds of a card purchase that count.
    refunds: Vec<Refunding>,
}

impl Posted {
    /// `signed` held by `holder` on `date`, without tags or refunds.
    pub(super) const fn new(holder: Holder, signed: Money, date: CalendarDate) -> Self {
        Self {
            holder,
            value: Value { signed, date },
            tags: Vec::new(),
            refunds: Vec::new(),
        }
    }

    pub(super) fn tagged(mut self, tags: Vec<TagId>) -> Self {
        self.tags = tags;
        self
    }

    pub(super) fn refunded(mut self, refunds: Vec<Refunding>) -> Self {
        self.refunds = refunds;
        self
    }

    pub(super) const fn account(&self) -> Option<AccountId> {
        match self.holder {
            Holder::Account(account, _) => Some(account),
            Holder::Card(_) => None,
        }
    }

    pub(super) const fn card(&self) -> Option<Carded> {
        match self.holder {
            Holder::Card(carded) => Some(carded),
            Holder::Account(..) => None,
        }
    }

    pub(super) const fn holder(&self) -> Holder {
        self.holder
    }

    /// What was posted, before refunds.
    pub(super) const fn signed(&self) -> Money {
        self.value.signed
    }

    /// What counts in the month of its date: what was posted less what was refunded.
    pub(super) fn net(&self) -> Money {
        let signed = self.value.signed;
        // A refund has the currency of its purchase and they never come to more than it.
        let mut refunded = self.refunds.iter().map(Refunding::amount);
        let found = refunded.try_fold(signed, Money::checked_add);
        found.unwrap_or(signed)
    }

    pub(super) const fn date(&self) -> CalendarDate {
        self.value.date
    }

    /// The refunds that count.
    pub(super) fn refunds(&self) -> &[Refunding] {
        &self.refunds
    }

    /// Notes what a refund event did to it.
    pub(super) fn take_refund(&mut self, change: RefundChange) {
        let id = change.refund();
        self.refunds.retain(|found| found.refund() != id);
        if let RefundChange::Put(refunding) = change {
            self.refunds.push(refunding);
        }
    }

    /// What a card purchase bills, none on an account.
    pub(super) fn billable(&self) -> Option<Billable> {
        let signed = self.signed();
        let billed = Money::new(signed.minor_units().saturating_neg(), signed.currency());
        self.card().map(|carded| {
            let found = Billable::new(self.date(), billed).in_installments(carded.plan());
            found.refunded(self.refunds.clone())
        })
    }

    pub(super) fn tags(&self) -> &[TagId] {
        &self.tags
    }
}

/// What a refund event does to its purchase.
#[derive(Debug, Clone, Copy)]
pub(super) enum RefundChange {
    /// The refund now has these values.
    Put(Refunding),
    /// It counts nowhere.
    Void(RefundRef),
}

impl RefundChange {
    pub(super) const fn refund(self) -> RefundRef {
        match self {
            Self::Put(refunding) => refunding.refund(),
            Self::Void(refund) => refund,
        }
    }
}

fn reference(refund: RefundId) -> RefundRef {
    RefundRef::from(Uuid::from(refund))
}

fn refunding(refund: RefundId, details: &RefundDetails) -> Refunding {
    let amount = details.amount().money();
    let found = Refunding::new(reference(refund), details.date(), amount);
    found
        .posted_on(details.posted())
        .by(details.terms().rule())
}

pub(super) fn refund_change(event: &RefundEvent) -> RefundChange {
    match event {
        RefundEvent::Registered(registration) => RefundChange::Put(refunding(
            registration.refund_id(),
            registration.details(),
        )),
        RefundEvent::Amended(refund, details) => RefundChange::Put(refunding(*refund, details)),
        RefundEvent::Voided(refund) => RefundChange::Void(reference(*refund)),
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
