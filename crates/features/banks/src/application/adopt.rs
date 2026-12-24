//! A typed institution is found among the person's banks, or made one of them.

use muninn_core::event_store::EventContext;

use super::{Asking, BankBook, BankChange, BankRefusal, Banks, PortError, WriteError};
use crate::domain::{
    BankDetails, BankEvent, BankId, BankKey, BankLabel, BankName, BankProfile, Institution,
    KnownBank,
};

/// A creation refused because the bank or its name is there is no failure here.
fn unless_held(written: Result<(), WriteError>) -> Result<(), WriteError> {
    match written {
        Err(WriteError::IdTaken | WriteError::NameTaken) => Ok(()),
        other => other,
    }
}

impl<R: Banks> BankBook<R> {
    /// The bank that stands for `typed`: the one made from it, the known one it names, the
    /// person's own of that name, or else a new one.
    ///
    /// # Errors
    ///
    /// [`BankRefusal::Unknown`] when `typed` is no name, and when the store fails.
    pub async fn adopt(&self, asking: Asking, typed: &str) -> Result<BankProfile, BankRefusal> {
        let institution = Institution::parse(typed).map_err(|_| BankRefusal::Unknown)?;
        self.ensure_known(asking).await?;
        match self.standing_for(asking, &institution).await? {
            Some(found) => Ok(found),
            None => self.made(asking, &institution).await,
        }
    }

    /// The bank `institution` already stands for, if any.
    async fn standing_for(
        &self,
        asking: Asking,
        institution: &Institution,
    ) -> Result<Option<BankProfile>, BankRefusal> {
        let derived = institution.derived_id(asking.owner());
        match (self.owned(asking, derived).await?, institution.known()) {
            (Some(found), _) => Ok(Some(found)),
            (None, Some(known)) => self.of_known(asking, known).await,
            (None, None) => self.holder(asking, institution.name()).await,
        }
    }

    /// The known bank, or the person's own that holds its name, so it was never made.
    async fn of_known(
        &self,
        asking: Asking,
        known: &KnownBank,
    ) -> Result<Option<BankProfile>, BankRefusal> {
        let seeded = self.owned(asking, known.seeded_id(asking.owner())).await?;
        let name = BankName::parse(known.name()).map_err(|_| BankRefusal::Unknown)?;
        match seeded {
            Some(found) => Ok(Some(found)),
            None => self.holder(asking, &name).await,
        }
    }

    async fn holder(
        &self,
        asking: Asking,
        name: &BankName,
    ) -> Result<Option<BankProfile>, BankRefusal> {
        Ok(self.banks().named(asking.owner(), &name.key()).await?)
    }

    async fn owned(
        &self,
        asking: Asking,
        bank_id: BankId,
    ) -> Result<Option<BankProfile>, BankRefusal> {
        let found = self.banks().by_id(bank_id).await?;
        Ok(muninn_core::ownership::owned_by(found, asking.owner()))
    }

    /// Another request may have made it since it was looked for, so it is read back.
    async fn made(
        &self,
        asking: Asking,
        institution: &Institution,
    ) -> Result<BankProfile, BankRefusal> {
        let key = BankKey::new(asking.owner(), institution.derived_id(asking.owner()));
        let label = BankLabel::new(institution.name().clone(), None);
        let event = BankEvent::Created(BankDetails::new(label, None));
        let context = EventContext::new(asking.owner(), self.now(), asking.correlation());
        let written = self
            .banks()
            .write(BankChange::new(key, event, context))
            .await;
        unless_held(written)?;
        let found = self.standing_for(asking, institution).await?;
        found.ok_or_else(|| PortError::Failed("the adopted bank is gone".into()).into())
    }
}
