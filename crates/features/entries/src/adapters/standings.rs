//! An [`AccountStandings`] of any type, so that the handlers need not name what `crates/server`
//! wires.

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use muninn_core::ids::UserId;
use muninn_core::money::InstallmentRefund;

use crate::application::{
    AccountStanding, AccountStandings, CardPurchase, CardStanding, CardStandings, CardStatement,
    PortError,
};
use crate::domain::{AccountId, CardId};

type Answer<'port> =
    Pin<Box<dyn Future<Output = Result<Option<AccountStanding>, PortError>> + Send + 'port>>;

type Stated<'port> =
    Pin<Box<dyn Future<Output = Result<Option<CardStatement>, PortError>> + Send + 'port>>;

type Ruled<'port> =
    Pin<Box<dyn Future<Output = Result<InstallmentRefund, PortError>> + Send + 'port>>;

trait Boxed: Send + Sync {
    fn boxed(&self, owner: UserId, account: AccountId) -> Answer<'_>;
    fn boxed_card(&self, owner: UserId, card: CardId) -> Answer<'_>;
    fn boxed_statement(&self, purchase: CardPurchase) -> Stated<'_>;
    fn boxed_rule(&self, owner: UserId, card: CardId) -> Ruled<'_>;
}

impl<T: AccountStandings + CardStandings> Boxed for T {
    fn boxed(&self, owner: UserId, account: AccountId) -> Answer<'_> {
        Box::pin(self.standing(owner, account))
    }

    fn boxed_card(&self, owner: UserId, card: CardId) -> Answer<'_> {
        Box::pin(self.card_standing(owner, card))
    }

    fn boxed_statement(&self, purchase: CardPurchase) -> Stated<'_> {
        Box::pin(self.statement(purchase))
    }

    fn boxed_rule(&self, owner: UserId, card: CardId) -> Ruled<'_> {
        Box::pin(self.refund_rule(owner, card))
    }
}

/// Some implementation of [`AccountStandings`] and [`CardStandings`].
#[derive(Clone)]
pub struct AnyStandings(Arc<dyn Boxed>);

impl AnyStandings {
    /// Holds `standings`.
    #[must_use]
    pub fn new(standings: impl AccountStandings + CardStandings) -> Self {
        Self(Arc::new(standings))
    }
}

impl fmt::Debug for AnyStandings {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AnyStandings")
    }
}

impl AccountStandings for AnyStandings {
    fn standing(
        &self,
        owner: UserId,
        account: AccountId,
    ) -> impl Future<Output = Result<Option<AccountStanding>, PortError>> + Send {
        self.0.boxed(owner, account)
    }
}

impl CardStandings for AnyStandings {
    fn card_standing(
        &self,
        owner: UserId,
        card: CardId,
    ) -> impl Future<Output = Result<Option<CardStanding>, PortError>> + Send {
        self.0.boxed_card(owner, card)
    }

    fn refund_rule(
        &self,
        owner: UserId,
        card: CardId,
    ) -> impl Future<Output = Result<InstallmentRefund, PortError>> + Send {
        self.0.boxed_rule(owner, card)
    }

    fn statement(
        &self,
        purchase: CardPurchase,
    ) -> impl Future<Output = Result<Option<CardStatement>, PortError>> + Send {
        self.0.boxed_statement(purchase)
    }
}
