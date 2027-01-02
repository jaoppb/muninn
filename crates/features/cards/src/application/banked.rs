//! What names a bank: register and edit, which check it, and reading it back to be shown.

use muninn_core::event_store::StreamVersion;

use super::book::Current;
use super::{
    Asking, BankProblem, CardBanks, CardBook, CardRefusal, Cards, Edit, LinkedBank, PortError,
    Request, Spending, Today, WriteError,
};
use crate::domain::{
    BankId, BankState, CardBank, CardDetails, CardEvent, CardProfile, CreditCard, Registration,
};

/// The bank and product asked for a card, and the bank it had.
#[derive(Clone, Copy)]
struct Choice<'card> {
    wanted: &'card CardBank,
    held: Option<BankId>,
}

/// Whether `bank` may be given what `choice` asks.
fn allowed(bank: &LinkedBank, choice: Choice<'_>) -> Result<(), BankProblem> {
    let kept = choice.held == Some(choice.wanted.bank_id());
    if matches!(bank.state(), BankState::Archived(_)) && !kept {
        return Err(BankProblem::Archived);
    }
    let product = choice.wanted.product();
    let offered = product.is_none_or(|key| bank.product(key).is_some());
    offered.then_some(()).ok_or(BankProblem::Product)
}

impl<R: Cards, S: Spending + CardBanks> CardBook<R, S> {
    /// A new card.
    ///
    /// # Errors
    ///
    /// When the id is taken, or the bank or its product is refused.
    pub async fn register(
        &self,
        request: Request,
        registration: Registration,
    ) -> Result<CardProfile, CardRefusal> {
        let taken = self.cards().by_id(request.key().card_id()).await?;
        taken.is_none().then_some(()).ok_or(WriteError::IdTaken)?;
        let wanted = registration.details().bank();
        let choice = Choice { wanted, held: None };
        self.accepted(request, choice).await?;
        let card = CreditCard::registered(&registration);
        let event = CardEvent::Registered(registration);
        self.cards().write(self.change(request, event)).await?;
        Ok(CardProfile::new(request.key(), card, StreamVersion::FIRST))
    }

    /// Replaces every editable value. The same values again change nothing and record nothing.
    ///
    /// # Errors
    ///
    /// When there is no such card, it changed meanwhile, is archived, the currency differs or
    /// the bank or its product is refused.
    pub async fn edit(&self, edit: Edit, details: CardDetails) -> Result<CardProfile, CardRefusal>
    where
        S: Today,
    {
        let current = self.current(edit).await?;
        let event = current.profile().card().edit(details.clone())?;
        // Unchanged values always pass: the bank is kept and it still offers the product.
        let choice = Choice {
            wanted: details.bank(),
            held: Some(current.profile().card().details().bank().bank_id()),
        };
        self.accepted(current.request(), choice).await?;
        match event {
            Some(event) => self.appended_today(current, event).await,
            None => Ok(current.profile().clone()),
        }
    }

    /// Records `event` as made on the person's today.
    async fn appended_today(
        &self,
        current: Current,
        event: CardEvent,
    ) -> Result<CardProfile, CardRefusal>
    where
        S: Today,
    {
        let today = self.today(current.request().key().owner()).await?;
        self.appended(current, event.dated(today)).await
    }

    /// Refuses a bank that is not the person's, an archived one the card did not have, and a
    /// product the bank does not offer.
    async fn accepted(&self, request: Request, choice: Choice<'_>) -> Result<(), CardRefusal> {
        let asking = Asking::new(request.key().owner(), request.correlation());
        let bank_id = choice.wanted.bank_id();
        let found = self.neighbours().find(asking, bank_id).await?;
        let bank = found.ok_or(BankProblem::Unknown)?;
        Ok(allowed(&bank, choice)?)
    }

    /// The bank of the person's card, as it is now.
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub async fn bank_of(
        &self,
        request: Request,
        profile: &CardProfile,
    ) -> Result<LinkedBank, CardRefusal> {
        let asking = Asking::new(request.key().owner(), request.correlation());
        let bank_id = profile.card().details().bank().bank_id();
        let found = self.neighbours().find(asking, bank_id).await?;
        Ok(found.ok_or_else(|| PortError::Failed("the bank is gone".into()))?)
    }
}
