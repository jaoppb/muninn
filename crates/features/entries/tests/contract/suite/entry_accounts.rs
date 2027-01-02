//! The bank accounts and credit cards the entries of a test are paid from.

use std::collections::HashMap;
use std::future::{Future, ready};
use std::sync::{Arc, Mutex, PoisonError};

use muninn_core::calendar::{CalendarDate, Month};
use muninn_core::ids::UserId;
use muninn_core::money::InstallmentRefund;
use muninn_entries::application::{
    AccountStanding, AccountStandings, CardPurchase, CardQuery, CardStanding, CardStandings,
    CardStatement, PortError,
};
use muninn_entries::domain::{AccountId, CardId};

use super::entry_support::Person;

type Owned = (UserId, AccountId);

/// The accounts and cards of the test, by owner and id.
#[derive(Debug, Clone, Default)]
pub(super) struct Accounts(
    Arc<Mutex<HashMap<Owned, AccountStanding>>>,
    Arc<Mutex<HashMap<(UserId, CardId), CardStanding>>>,
    Arc<Mutex<HashMap<(UserId, CardId), InstallmentRefund>>>,
    Arc<Mutex<HashMap<Owned, AccountStanding>>>,
);

impl Accounts {
    pub(super) fn set(&self, person: Person, standing: AccountStanding) {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.insert((person.owner, person.account), standing);
    }

    /// What the account of `person` becomes right after it is next read: a change that happens
    /// between the check and the write.
    pub(super) fn turning(&self, person: Person, then: AccountStanding) {
        let mut all = self.3.lock().unwrap_or_else(PoisonError::into_inner);
        all.insert((person.owner, person.account), then);
    }

    /// The card `key` names, whose purchases before [`OPEN_FROM`] are on a closed statement.
    pub(super) fn card(&self, key: CardQuery, standing: CardStanding) {
        let mut all = self.1.lock().unwrap_or_else(PoisonError::into_inner);
        all.insert((key.owner(), key.card()), standing);
    }

    /// The refund rule of the card `key` names, `credit` without one.
    pub(super) fn ruled(&self, key: CardQuery, rule: InstallmentRefund) {
        let mut all = self.2.lock().unwrap_or_else(PoisonError::into_inner);
        all.insert((key.owner(), key.card()), rule);
    }

    fn found(&self, owner: UserId, card: CardId) -> Option<CardStanding> {
        let all = self.1.lock().unwrap_or_else(PoisonError::into_inner);
        all.get(&(owner, card)).copied()
    }
}

impl AccountStandings for Accounts {
    fn standing(
        &self,
        owner: UserId,
        account: AccountId,
    ) -> impl Future<Output = Result<Option<AccountStanding>, PortError>> + Send {
        let key = (owner, account);
        let then = self
            .3
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&key);
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let seen = all.get(&key).copied();
        all.extend(then.map(|then| (key, then)));
        drop(all);
        ready(Ok(seen))
    }
}

impl CardStandings for Accounts {
    fn card_standing(
        &self,
        owner: UserId,
        card: CardId,
    ) -> impl Future<Output = Result<Option<CardStanding>, PortError>> + Send {
        ready(Ok(self.found(owner, card)))
    }

    fn refund_rule(
        &self,
        owner: UserId,
        card: CardId,
    ) -> impl Future<Output = Result<InstallmentRefund, PortError>> + Send {
        let all = self.2.lock().unwrap_or_else(PoisonError::into_inner);
        ready(Ok(all.get(&(owner, card)).copied().unwrap_or_default()))
    }

    fn statement(
        &self,
        purchase: CardPurchase,
    ) -> impl Future<Output = Result<Option<CardStatement>, PortError>> + Send {
        let found = self.found(purchase.owner(), purchase.card());
        ready(found.map(|_| statement_of(purchase.date())).transpose())
    }
}

fn day(text: &str) -> Result<CalendarDate, PortError> {
    let parsed = text.parse::<CalendarDate>();
    parsed.map_err(|error| PortError::Failed(error.into()))
}

/// The open statement of the test closing on `closing`, named by the month it closes in.
fn statement_closing(closing: CalendarDate) -> CardStatement {
    CardStatement::open(closing, Month::containing(closing))
}

fn statement_of(purchase: CalendarDate) -> Result<CardStatement, PortError> {
    let open_from = day(OPEN_FROM)?;
    if purchase < open_from {
        return Ok(statement_closing(open_from).closed());
    }
    Ok(statement_closing(day(NEXT)?))
}

/// The day the open statement of every test card starts: purchases before it are closed.
pub(super) const OPEN_FROM: &str = "2026-02-10";

/// The closing date of every open statement of the test.
const NEXT: &str = "2099-12-31";
