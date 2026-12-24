//! What the slices `cards` and `entries` need from each other.

use muninn_cards::application::{
    CardRefusal, PortError as CardsPortError, Spending, SpendingQuery,
};
use muninn_cards::domain::{
    CardKey, CardState, CreditCardId, PlaceRef, Purchase, PurchaseDetail, PurchaseId,
    StatementState, TagRef,
};
use muninn_core::Uuid;
use muninn_core::ids::UserId;
use muninn_core::money::Money;
use muninn_entries::application::{
    Busy, CardCharges, CardPurchase, CardQuery, CardStanding, CardStandings, CardStatement,
    PortError as EntriesPortError,
};
use muninn_entries::domain::{CardId, EntryProfile, ExpenseKind};

use crate::movements::BookStandings;

/// What was spent on a card is the expenses charged on it.
#[derive(Debug, Clone)]
pub struct EntrySpending<C>(C);

impl<C> EntrySpending<C> {
    /// Sums over `charges`.
    #[must_use]
    pub const fn new(charges: C) -> Self {
        Self(charges)
    }
}

fn to_cards(error: EntriesPortError) -> CardsPortError {
    match error {
        EntriesPortError::Busy(cause) => CardsPortError::Busy(cause),
        EntriesPortError::Failed(cause) => CardsPortError::Failed(cause),
    }
}

impl<C: CardCharges> Spending for EntrySpending<C> {
    async fn spent(&self, query: SpendingQuery) -> Result<Money, CardsPortError> {
        let key = query.key();
        let card = CardId::from(Uuid::from(key.card_id()));
        let query = CardQuery::new(key.owner(), card, query.currency());
        self.0.charged(query).await.map_err(to_cards)
    }

    async fn purchases(&self, query: SpendingQuery) -> Result<Vec<Purchase>, CardsPortError> {
        let key = query.key();
        let card = CardId::from(Uuid::from(key.card_id()));
        let query = CardQuery::new(key.owner(), card, query.currency());
        let found = self.0.purchases(query).await.map_err(to_cards)?;
        Ok(found.iter().map(purchase).collect())
    }
}

/// An expense as a statement lists it.
fn purchase(found: &EntryProfile<ExpenseKind>) -> Purchase {
    let details = found.entry().details();
    let (posting, description) = (details.posting(), details.description());
    let tags = description.tags().iter();
    let place = PlaceRef::from(Uuid::from(description.counterparty()));
    let tags = tags.map(|tag| TagRef::from(Uuid::from(tag))).collect();
    let detail = PurchaseDetail::new(place, description.note().cloned(), tags);
    let expense = PurchaseId::from(Uuid::from(found.key().entry_id()));
    let drafted = Purchase::drafted(expense, posting.date(), posting.amount().money());
    drafted.in_installments(posting.plan()).with(detail)
}

fn card_key(owner: UserId, card: CardId) -> CardKey {
    CardKey::new(owner, CreditCardId::from(Uuid::from(card)))
}

/// What a refused read of a card means to `entries`: no such card is no answer.
fn absent<T>(refusal: CardRefusal) -> Result<Option<T>, EntriesPortError> {
    match refusal {
        CardRefusal::Unknown => Ok(None),
        CardRefusal::Port(CardsPortError::Busy(_)) => Err(EntriesPortError::Busy(Busy.into())),
        other => Err(EntriesPortError::Failed(other.into())),
    }
}

impl CardStandings for BookStandings {
    async fn card_standing(
        &self,
        owner: UserId,
        card: CardId,
    ) -> Result<Option<CardStanding>, EntriesPortError> {
        let found = self.cards().get(card_key(owner, card)).await;
        let found = match found {
            Ok(found) => found,
            Err(refusal) => return absent(refusal),
        };
        let limit = found.card().details().limit().money();
        let standing = CardStanding::open(limit.currency());
        Ok(Some(match found.card().state() {
            CardState::Open => standing,
            CardState::Archived => standing.archived(),
        }))
    }

    async fn statement(
        &self,
        purchase: CardPurchase,
    ) -> Result<Option<CardStatement>, EntriesPortError> {
        let key = card_key(purchase.owner(), purchase.card());
        let found = self.cards().statement(key, purchase.date()).await;
        let found = match found {
            Ok(found) => found,
            Err(refusal) => return absent(refusal),
        };
        let statement = CardStatement::open(found.closing());
        Ok(Some(match found.state() {
            StatementState::Open => statement,
            StatementState::Closed => statement.closed(),
        }))
    }
}
