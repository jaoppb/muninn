//! The bank accounts the entries of a test are on.

use std::collections::HashMap;
use std::future::{Future, ready};
use std::sync::{Arc, Mutex, PoisonError};

use muninn_core::ids::UserId;
use muninn_entries::application::{AccountStanding, AccountStandings, PortError};
use muninn_entries::domain::AccountId;

use super::entry_support::Person;

type Owned = (UserId, AccountId);

/// The accounts of the test, by owner and id.
#[derive(Debug, Clone, Default)]
pub(super) struct Accounts(Arc<Mutex<HashMap<Owned, AccountStanding>>>);

impl Accounts {
    pub(super) fn set(&self, person: Person, standing: AccountStanding) {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.insert((person.owner, person.account), standing);
    }
}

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
