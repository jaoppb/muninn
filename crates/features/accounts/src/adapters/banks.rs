//! A [`BankDirectory`] of any type, so that the handlers need not name what `crates/server`
//! wires.

use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use crate::application::{Asking, BankDirectory, LinkedBank, PortError};
use crate::domain::{BankId, Institution};

type Answer<'port, T> = Pin<Box<dyn Future<Output = Result<T, PortError>> + Send + 'port>>;

trait Boxed: Send + Sync {
    fn boxed_find(&self, asking: Asking, bank_id: BankId) -> Answer<'_, Option<LinkedBank>>;

    fn boxed_adopt<'port>(
        &'port self,
        asking: Asking,
        institution: &'port Institution,
    ) -> Answer<'port, LinkedBank>;
}

impl<T: BankDirectory> Boxed for T {
    fn boxed_find(&self, asking: Asking, bank_id: BankId) -> Answer<'_, Option<LinkedBank>> {
        Box::pin(self.find(asking, bank_id))
    }

    fn boxed_adopt<'port>(
        &'port self,
        asking: Asking,
        institution: &'port Institution,
    ) -> Answer<'port, LinkedBank> {
        Box::pin(self.adopt(asking, institution))
    }
}

/// Some implementation of [`BankDirectory`].
#[derive(Clone)]
pub struct AnyBankDirectory(Arc<dyn Boxed>);

impl AnyBankDirectory {
    /// Holds `banks`.
    #[must_use]
    pub fn new(banks: impl BankDirectory) -> Self {
        Self(Arc::new(banks))
    }
}

impl fmt::Debug for AnyBankDirectory {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AnyBankDirectory")
    }
}

impl BankDirectory for AnyBankDirectory {
    fn find(
        &self,
        asking: Asking,
        bank_id: BankId,
    ) -> impl Future<Output = Result<Option<LinkedBank>, PortError>> + Send {
        self.0.boxed_find(asking, bank_id)
    }

    async fn adopt(
        &self,
        asking: Asking,
        institution: &Institution,
    ) -> Result<LinkedBank, PortError> {
        self.0.boxed_adopt(asking, institution).await
    }
}
