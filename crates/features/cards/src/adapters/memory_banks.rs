//! The in-memory fake of [`CardBanks`].

use std::fmt;
use std::future::{Future, ready};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use muninn_core::ids::UserId;

use crate::application::{Asking, CardBanks, LinkedBank, PortError};
use crate::domain::BankId;

#[derive(Clone)]
struct Held {
    owner: UserId,
    bank: LinkedBank,
}

/// Banks in memory. Clones share them.
#[derive(Clone, Default)]
pub struct MemoryCardBanks(Arc<Mutex<Vec<Held>>>);

impl fmt::Debug for MemoryCardBanks {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("MemoryCardBanks")
    }
}

impl MemoryCardBanks {
    fn held(&self) -> MutexGuard<'_, Vec<Held>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Gives `owner` the bank, replacing the one with its id.
    pub fn keep(&self, owner: UserId, bank: LinkedBank) {
        let mut held = self.held();
        held.retain(|one| one.bank.bank_id() != bank.bank_id());
        held.push(Held { owner, bank });
    }

    fn by_id(&self, owner: UserId, bank_id: BankId) -> Option<LinkedBank> {
        let held = self.held().clone();
        let mut own = held.into_iter().filter(|one| one.owner == owner);
        own.find(|one| one.bank.bank_id() == bank_id)
            .map(|one| one.bank)
    }
}

impl CardBanks for MemoryCardBanks {
    fn find(
        &self,
        asking: Asking,
        bank_id: BankId,
    ) -> impl Future<Output = Result<Option<LinkedBank>, PortError>> + Send {
        ready(Ok(self.by_id(asking.owner(), bank_id)))
    }
}
