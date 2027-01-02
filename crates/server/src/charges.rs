//! What the slices `cards` and `entries` need from each other.

use muninn_cards::application::{
    CardRefusal, PortError as CardsPortError, Spending, SpendingQuery,
};
use muninn_cards::domain::{
    CardKey, CardProfile, CardState, CreditCard, CreditCardId, PlaceRef, Purchase, PurchaseDetail,
    PurchaseId, RefundRef, Refunding, StatementState, TagRef,
};
use muninn_core::Uuid;
use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::{Guard, StreamRef};
use muninn_core::ids::UserId;
use muninn_core::money::{InstallmentRefund, Money};
use muninn_entries::application::{
    Busy, CardCharge, CardCharges, CardPurchase, CardQuery, CardStanding, CardStandings,
    CardStatement, PortError as EntriesPortError,
};
use muninn_entries::domain::{CardId, Refund};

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

/// What a card that cannot be read means for a refund's rule.
fn without_rule(refusal: CardRefusal) -> Result<InstallmentRefund, EntriesPortError> {
    let gone = absent(refusal)?;
    gone.ok_or_else(|| EntriesPortError::Failed("the card is gone".into()))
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

/// A refund as the statements take it off.
fn refunding(refund: &Refund) -> Refunding {
    let registration = refund.registration();
    let details = registration.details();
    let reference = RefundRef::from(Uuid::from(registration.refund_id()));
    let found = Refunding::new(reference, details.date(), details.amount().money());
    found
        .posted_on(details.posted())
        .ruled_by(details.terms().rule())
}

/// An expense as a statement lists it.
fn purchase(charge: &CardCharge) -> Purchase {
    let found = charge.purchase();
    let details = found.entry().details();
    let (posting, description) = (details.posting(), details.description());
    let tags = description.tags().iter();
    let place = PlaceRef::from(Uuid::from(description.counterparty()));
    let tags = tags.map(|tag| TagRef::from(Uuid::from(tag))).collect();
    let detail = PurchaseDetail::new(place, description.note().cloned(), tags);
    let expense = PurchaseId::from(Uuid::from(found.key().entry_id()));
    let drafted = Purchase::drafted(expense, posting.date(), posting.amount().money());
    let refunds = charge.refunds().iter().map(refunding).collect();
    let drafted = drafted.in_installments(posting.plan());
    drafted.refunded(refunds).with(detail)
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

/// The card's stream as `found` read it: its cycle, and so its statements, change only there.
fn held(found: &CardProfile) -> Guard {
    let key = found.key();
    let stream = StreamRef::<CreditCard>::new(key.owner(), key.card_id());
    Guard::held_at(stream, found.version())
}

impl BookStandings {
    /// The statement of a purchase on `date`, with the card read first, so that a cycle edited
    /// after the read moves the guard.
    async fn read_statement(
        &self,
        key: CardKey,
        date: CalendarDate,
    ) -> Result<CardStatement, CardRefusal> {
        let card = self.cards().get(key).await?;
        let found = self.cards().statement(key, date).await?;
        let month = found.month();
        let found = found.statement();
        let statement = CardStatement::open(found.closing(), month).seen_at(held(&card));
        Ok(match found.state() {
            StatementState::Open => statement,
            StatementState::Closed => statement.closed(),
        })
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
        let standing = CardStanding::open(limit.currency()).seen_at(held(&found));
        Ok(Some(match found.card().state() {
            CardState::Open => standing,
            CardState::Archived => standing.archived(),
        }))
    }

    async fn refund_rule(
        &self,
        owner: UserId,
        card: CardId,
    ) -> Result<InstallmentRefund, EntriesPortError> {
        let found = self.cards().get(card_key(owner, card)).await;
        let found = match found {
            Ok(found) => found,
            Err(refusal) => return without_rule(refusal),
        };
        Ok(found.card().installment_refund())
    }

    async fn statement(
        &self,
        purchase: CardPurchase,
    ) -> Result<Option<CardStatement>, EntriesPortError> {
        let key = card_key(purchase.owner(), purchase.card());
        let read = self.read_statement(key, purchase.date()).await;
        match read {
            Ok(statement) => Ok(Some(statement)),
            Err(refusal) => absent(refusal),
        }
    }
}
