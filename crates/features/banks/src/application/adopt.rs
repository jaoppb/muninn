//! A typed institution is found among the person's banks, or made one of them.

use muninn_core::event_store::EventContext;

use super::{Asking, BankBook, BankChange, BankRefusal, Banks, PortError, WriteError};
use crate::domain::{BankDetails, BankEvent, BankId, BankKey, BankLabel, BankProfile, Institution};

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
        if let Some(found) = self.standing_for(asking, &institution).await? {
            return Ok(found);
        }
        self.make(asking, &institution).await?;
        let found = self.standing_for(asking, &institution).await?;
        found.ok_or_else(|| PortError::Failed("the adopted bank is gone".into()).into())
    }

    async fn standing_for(
        &self,
        asking: Asking,
        institution: &Institution,
    ) -> Result<Option<BankProfile>, BankRefusal> {
        let owner = asking.owner();
        if let Some(found) = self.owned(asking, institution.derived_id(owner)).await? {
            return Ok(Some(found));
        }
        let Some(known) = institution.known() else {
            let key = institution.name().key();
            return Ok(self.banks().named(owner, &key).await?);
        };
        if let Some(found) = self.owned(asking, known.seeded_id(owner)).await? {
            return Ok(Some(found));
        }
        // The person's own bank holds the known name, so the known one was never made.
        let key = Institution::parse(known.name()).map_err(|_| BankRefusal::Unknown)?;
        Ok(self.banks().named(owner, &key.name().key()).await?)
    }

    async fn owned(
        &self,
        asking: Asking,
        bank_id: BankId,
    ) -> Result<Option<BankProfile>, BankRefusal> {
        let found = self.banks().by_id(bank_id).await?;
        Ok(muninn_core::ownership::owned_by(found, asking.owner()))
    }

    /// Another request may have made it since it was looked for.
    async fn make(&self, asking: Asking, institution: &Institution) -> Result<(), BankRefusal> {
        let key = BankKey::new(asking.owner(), institution.derived_id(asking.owner()));
        let label = BankLabel::new(institution.name().clone(), None);
        let event = BankEvent::Created(BankDetails::new(label, None));
        let context = EventContext::new(asking.owner(), self.now(), asking.correlation());
        let change = BankChange::new(key, event, context);
        match self.banks().write(change).await {
            Ok(()) | Err(WriteError::IdTaken | WriteError::NameTaken) => Ok(()),
            Err(error) => Err(error.into()),
        }
    }
}
