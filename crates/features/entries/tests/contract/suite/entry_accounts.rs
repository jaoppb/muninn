//! The bank accounts and credit cards the entries of a test are paid from.

use std::collections::HashMap;
use std::future::{Future, ready};
use std::sync::{Arc, Mutex, PoisonError};

use muninn_core::calendar::CalendarDate;
use muninn_core::ids::UserId;
use muninn_entries::application::{
    AccountStanding, AccountStandings, CardPurchase, CardStanding, CardStandings, CardStatement,
    PortError,
};
use muninn_entries::domain::{AccountId, CardId};

use super::entry_support::Person;

type Owned = (UserId, AccountId);

/// A card of the test: its standing and the day its open statement starts, when the statement
/// before it closed.
#[derive(Debug, Clone, Copy)]
struct Card {
    standing: CardStanding,
    closed_before: CalendarDate,
}

/// The accounts and cards of the test, by owner and id.
#[derive(Debug, Clone, Default)]
pub(super) struct Accounts(
    Arc<Mutex<HashMap<Owned, AccountStanding>>>,
    Arc<Mutex<HashMap<(UserId, CardId), Card>>>,
);

impl Accounts {
    pub(super) fn set(&self, person: Person, standing: AccountStanding) {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.insert((person.owner, person.account), standing);
    }

    /// `owner`'s `card`, whose purchases before `closed_before` are on a closed statement.
    pub(super) fn card(
        &self,
        owner: UserId,
        card: CardId,
        standing: CardStanding,
        closed_before: &str,
    ) {
        let closed_before = closed_before.parse().unwrap_or_else(|_| unreachable!());
        let card_of = Card {
            standing,
            closed_before,
        };
        let mut all = self.1.lock().unwrap_or_else(PoisonError::into_inner);
        all.insert((owner, card), card_of);
    }

    fn found(&self, owner: UserId, card: CardId) -> Option<Card> {
        let all = self.1.lock().unwrap_or_else(PoisonError::into_inner);
        all.get(&(owner, card)).copied()
    }
}

impl CardStandings for Accounts {
    fn card_standing(
        &self,
        owner: UserId,
        card: CardId,
    ) -> impl Future<Output = Result<Option<CardStanding>, PortError>> + Send {
        ready(Ok(self.found(owner, card).map(|card| card.standing)))
    }

    fn statement(
        &self,
        purchase: CardPurchase,
    ) -> impl Future<Output = Result<Option<CardStatement>, PortError>> + Send {
        let found = self.found(purchase.owner(), purchase.card());
        let statement = found.map(|card| {
            if purchase.date() < card.closed_before {
                CardStatement::open(card.closed_before).closed()
            } else {
                CardStatement::open(NEXT.parse().unwrap_or_else(|_| unreachable!()))
            }
        });
        ready(Ok(statement))
    }
}

/// The closing date of every open statement of the test.
pub(super) const NEXT: &str = "2099-12-31";

impl AccountStandings for Accounts {
    fn standing(
        &self,
        owner: UserId,
        account: AccountId,
    ) -> impl Future<Output = Result<Option<AccountStanding>, PortError>> + Send {
        let all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        ready(Ok(all.get(&(owner, account)).copied()))
    }
}
