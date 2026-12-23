//! What the entry use cases need from the outside.

use std::future::Future;

use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::{EventContext, ExpectedVersion};
use muninn_core::ids::UserId;
use muninn_core::money::{Currency, Money};

use crate::application::{PortError, WriteError};
use crate::domain::{AccountId, CardId, EntryEvent, EntryId, EntryKey, EntryKind, EntryProfile};

/// One event to add to one entry.
#[derive(Debug, Clone)]
pub struct EntryChange<K: EntryKind> {
    key: EntryKey,
    expected: ExpectedVersion,
    event: EntryEvent<K>,
    context: EventContext,
}

impl<K: EntryKind> EntryChange<K> {
    /// The first event of the entry `key`, which must have no stream yet.
    #[must_use]
    pub const fn new(key: EntryKey, event: EntryEvent<K>, context: EventContext) -> Self {
        Self {
            key,
            expected: ExpectedVersion::NoStream,
            event,
            context,
        }
    }

    /// The same change to an entry whose stream is at `expected`.
    #[must_use]
    pub const fn expecting(mut self, expected: ExpectedVersion) -> Self {
        self.expected = expected;
        self
    }

    /// Which entry.
    #[must_use]
    pub const fn key(&self) -> EntryKey {
        self.key
    }

    /// Where its stream must be.
    #[must_use]
    pub const fn expected(&self) -> ExpectedVersion {
        self.expected
    }

    /// What happens to it.
    #[must_use]
    pub const fn event(&self) -> &EntryEvent<K> {
        &self.event
    }

    /// Who does it, when and why.
    #[must_use]
    pub const fn context(&self) -> EventContext {
        self.context
    }
}

/// The entries of one kind, of every person.
pub trait EntryRepository: Send + Sync + 'static {
    /// The kind it holds.
    type Kind: EntryKind;

    /// The entry with this id, whoever owns it.
    fn by_id(
        &self,
        entry_id: EntryId,
    ) -> impl Future<Output = Result<Option<EntryProfile<Self::Kind>>, PortError>> + Send;

    /// Appends the event, unless the id is taken or the stream moved.
    fn write(
        &self,
        change: EntryChange<Self::Kind>,
    ) -> impl Future<Output = Result<(), WriteError>> + Send;
}

/// Whether an account takes new entries, and in which currency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccountStanding {
    currency: Currency,
    availability: Availability,
}

/// Whether an account takes new entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Availability {
    Open,
    Archived,
}

impl AccountStanding {
    /// An open account in `currency`.
    #[must_use]
    pub const fn open(currency: Currency) -> Self {
        Self {
            currency,
            availability: Availability::Open,
        }
    }

    /// The same account, archived.
    #[must_use]
    pub const fn archived(mut self) -> Self {
        self.availability = Availability::Archived;
        self
    }

    /// Its currency.
    #[must_use]
    pub const fn currency(self) -> Currency {
        self.currency
    }

    /// Whether it is archived.
    #[must_use]
    pub const fn is_archived(self) -> bool {
        matches!(self.availability, Availability::Archived)
    }
}

/// The bank accounts, which another slice owns.
pub trait AccountStandings: Send + Sync + 'static {
    /// The standing of `owner`'s account, `None` when they have none with this id.
    fn standing(
        &self,
        owner: UserId,
        account: AccountId,
    ) -> impl Future<Output = Result<Option<AccountStanding>, PortError>> + Send;
}

/// Which entries a sum is over: one account of one person, from a day on, in one currency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlowQuery {
    owner: UserId,
    account: AccountId,
    from: CalendarDate,
    currency: Currency,
}

impl FlowQuery {
    /// What moved `owner`'s `account` on `from` and later, in BRL until
    /// [`FlowQuery::in_currency`].
    #[must_use]
    pub fn new(owner: UserId, account: AccountId, from: CalendarDate) -> Self {
        Self {
            owner,
            account,
            from,
            currency: Currency::default(),
        }
    }

    /// The same in `currency`.
    #[must_use]
    pub const fn in_currency(mut self, currency: Currency) -> Self {
        self.currency = currency;
        self
    }

    /// The person.
    #[must_use]
    pub const fn owner(&self) -> UserId {
        self.owner
    }

    /// The account.
    #[must_use]
    pub const fn account(&self) -> AccountId {
        self.account
    }

    /// The first day that counts.
    #[must_use]
    pub const fn from(&self) -> CalendarDate {
        self.from
    }

    /// The currency.
    #[must_use]
    pub const fn currency(&self) -> Currency {
        self.currency
    }
}

/// What the entries moved on an account.
pub trait AccountFlows: Send + Sync + 'static {
    /// The sum of the entries that count, money entering as positive and leaving as negative.
    fn net(&self, query: FlowQuery) -> impl Future<Output = Result<Money, PortError>> + Send;
}

/// Whether a card takes new purchases, and in which currency: the same as an account.
pub type CardStanding = AccountStanding;

/// A purchase on a card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardPurchase {
    owner: UserId,
    card: CardId,
    date: CalendarDate,
}

impl CardPurchase {
    /// A purchase of `owner` on `card` on `date`.
    #[must_use]
    pub const fn new(owner: UserId, card: CardId, date: CalendarDate) -> Self {
        Self { owner, card, date }
    }

    /// The person.
    #[must_use]
    pub const fn owner(&self) -> UserId {
        self.owner
    }

    /// The card.
    #[must_use]
    pub const fn card(&self) -> CardId {
        self.card
    }

    /// The day.
    #[must_use]
    pub const fn date(&self) -> CalendarDate {
        self.date
    }
}

/// The statement a purchase is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardStatement {
    closing: CalendarDate,
    closed: bool,
}

impl CardStatement {
    /// The open statement closing on `closing`.
    #[must_use]
    pub const fn open(closing: CalendarDate) -> Self {
        Self {
            closing,
            closed: false,
        }
    }

    /// The same, closed.
    #[must_use]
    pub const fn closed(mut self) -> Self {
        self.closed = true;
        self
    }

    /// Its closing date.
    #[must_use]
    pub const fn closing(self) -> CalendarDate {
        self.closing
    }

    /// Whether nothing that moves money changes on it.
    #[must_use]
    pub const fn is_closed(self) -> bool {
        self.closed
    }
}

/// The credit cards, which another slice owns.
pub trait CardStandings: Send + Sync + 'static {
    /// The standing of `owner`'s card, `None` when they have none with this id.
    fn card_standing(
        &self,
        owner: UserId,
        card: CardId,
    ) -> impl Future<Output = Result<Option<CardStanding>, PortError>> + Send;

    /// The statement the purchase is on, `None` when the person has no such card.
    fn statement(
        &self,
        purchase: CardPurchase,
    ) -> impl Future<Output = Result<Option<CardStatement>, PortError>> + Send;
}

/// Which purchases a sum is over: those on one card of one person, in one currency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardQuery {
    owner: UserId,
    card: CardId,
    currency: Currency,
}

impl CardQuery {
    /// What `owner` spent on `card` in `currency`.
    #[must_use]
    pub const fn new(owner: UserId, card: CardId, currency: Currency) -> Self {
        Self {
            owner,
            card,
            currency,
        }
    }

    /// The person.
    #[must_use]
    pub const fn owner(&self) -> UserId {
        self.owner
    }

    /// The card.
    #[must_use]
    pub const fn card(&self) -> CardId {
        self.card
    }

    /// The currency.
    #[must_use]
    pub const fn currency(&self) -> Currency {
        self.currency
    }
}

/// What was charged on cards.
pub trait CardCharges: Send + Sync + 'static {
    /// The sum of the purchases that count, on any date.
    fn charged(&self, query: CardQuery) -> impl Future<Output = Result<Money, PortError>> + Send;
}
