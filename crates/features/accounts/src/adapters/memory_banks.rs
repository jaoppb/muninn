//! The in-memory fake of [`BankDirectory`].

use std::fmt;
use std::future::{Future, ready};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::text::folded;
use muninn_shared::ids::UuidV7Ids;

use crate::application::{Asking, BankDirectory, LinkedBank, PortError};
use crate::domain::{BankId, BankTitle, Institution};

#[derive(Clone)]
struct Held {
    owner: UserId,
    bank: LinkedBank,
}

/// Banks in memory. Clones share them.
#[derive(Clone, Default)]
pub struct MemoryBankDirectory(Arc<Mutex<Vec<Held>>>);

impl fmt::Debug for MemoryBankDirectory {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("MemoryBankDirectory")
    }
}

impl MemoryBankDirectory {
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

    fn by_name(&self, owner: UserId, name: &str) -> Option<LinkedBank> {
        let wanted = folded(name);
        let held = self.held().clone();
        let mut own = held.into_iter().filter(|one| one.owner == owner);
        own.find(|one| folded(one.bank.title().as_str()) == wanted)
            .map(|one| one.bank)
    }

    fn made(&self, owner: UserId, institution: &Institution) -> LinkedBank {
        let title = BankTitle::new(institution.as_str().to_owned());
        let bank = LinkedBank::new(UuidV7Ids.generate(), title);
        self.keep(owner, bank.clone());
        bank
    }

    fn adopted(&self, owner: UserId, institution: &Institution) -> LinkedBank {
        let found = self.by_name(owner, institution.as_str());
        found.unwrap_or_else(|| self.made(owner, institution))
    }
}

impl BankDirectory for MemoryBankDirectory {
    fn find(
        &self,
        asking: Asking,
        bank_id: BankId,
    ) -> impl Future<Output = Result<Option<LinkedBank>, PortError>> + Send {
        ready(Ok(self.by_id(asking.owner(), bank_id)))
    }

    fn adopt(
        &self,
        asking: Asking,
        institution: &Institution,
    ) -> impl Future<Output = Result<LinkedBank, PortError>> + Send {
        ready(Ok(self.adopted(asking.owner(), institution)))
    }
}
