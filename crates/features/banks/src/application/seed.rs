//! The known banks a person has not got yet are made before their banks are used.

use muninn_core::event_store::EventContext;
use muninn_core::ids::UserId;

use super::{Asking, BankBook, BankChange, BankRefusal, Banks, WriteError};
use crate::domain::{BankDetails, BankEvent, BankKey, BankLabel, BankName, BankProfile, KnownBank};

/// Whether `owner` has the bank made from `known`, or one that holds its name.
fn has(held: &[BankProfile], owner: UserId, known: &KnownBank) -> bool {
    let bank_id = known.seeded_id(owner);
    let name = BankName::parse(known.name()).map(|name| name.key());
    held.iter().any(|bank| {
        bank.key().bank_id() == bank_id || name.as_ref().is_ok_and(|key| bank.name().key() == *key)
    })
}

async fn seed_each<R: Banks>(
    book: &BankBook<R>,
    asking: Asking,
    missing: Vec<&'static KnownBank>,
) -> Result<(), BankRefusal> {
    for known in missing {
        book.seed(asking, known).await?;
    }
    Ok(())
}

impl<R: Banks> BankBook<R> {
    /// Makes the known banks `asking` has not got, once each.
    pub(super) async fn ensure_known(&self, asking: Asking) -> Result<(), BankRefusal> {
        let held = self.banks().held(asking.owner()).await?;
        let known = KnownBank::all().iter();
        let missing = known.filter(|known| !has(&held, asking.owner(), known));
        seed_each(self, asking, missing.collect()).await
    }

    /// Another request may have made it, or taken its name, since it was looked for.
    async fn seed(&self, asking: Asking, known: &'static KnownBank) -> Result<(), BankRefusal> {
        let key = BankKey::new(asking.owner(), known.seeded_id(asking.owner()));
        let name = BankName::parse(known.name()).map_err(|_| BankRefusal::Unknown)?;
        let label = BankLabel::new(name, known.icon());
        let event = BankEvent::Created(BankDetails::new(label, Some(known)));
        let context = EventContext::new(asking.owner(), self.now(), asking.correlation());
        let written = self
            .banks()
            .write(BankChange::new(key, event, context))
            .await;
        match written {
            Ok(()) | Err(WriteError::IdTaken | WriteError::NameTaken) => Ok(()),
            Err(error) => Err(error.into()),
        }
    }
}
