//! What the entry use cases need to know about credit cards, and what `cards` asks of them.

use std::future::Future;

use muninn_core::calendar::CalendarDate;
use muninn_core::ids::UserId;
use muninn_core::money::{Currency, Money};

use super::AccountStanding;
use crate::application::PortError;
use crate::domain::{CardId, EntryProfile, ExpenseKind};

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
    state: CardStatementState,
}

/// Whether a statement still takes changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CardStatementState {
    Open,
    Closed,
}

impl CardStatement {
    /// The open statement closing on `closing`.
    #[must_use]
    pub const fn open(closing: CalendarDate) -> Self {
        Self {
            closing,
            state: CardStatementState::Open,
        }
    }

    /// The same, closed.
    #[must_use]
    pub const fn closed(mut self) -> Self {
        self.state = CardStatementState::Closed;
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
        matches!(self.state, CardStatementState::Closed)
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

    /// The purchases that count, on any date, newest first.
    fn purchases(
        &self,
        query: CardQuery,
    ) -> impl Future<Output = Result<Vec<EntryProfile<ExpenseKind>>, PortError>> + Send;
}
