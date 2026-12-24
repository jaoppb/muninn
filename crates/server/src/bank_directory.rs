//! What the slice `accounts` asks the slice `banks`.

use std::sync::Arc;

use muninn_accounts::application::{Asking, BankDirectory, LinkedBank, PortError};
use muninn_accounts::domain::{BankId, BankState, BankTitle, Institution};
use muninn_banks::adapters::sqlite::SqliteBanks;
use muninn_banks::application::{
    Asking as BanksAsking, BankBook, BankRefusal, PortError as BanksPortError, Request, WriteError,
};
use muninn_banks::domain::{BankId as SavedBankId, BankProfile, BankState as SavedState};
use muninn_core::Uuid;
use muninn_core::calendar::Clock;
use muninn_shared::store::Store;

/// The banks of a person, asked of the `banks` slice.
#[derive(Debug)]
pub struct BookBanks(BankBook<SqliteBanks>);

impl BookBanks {
    /// Asking the banks in `store`.
    #[must_use]
    pub fn new(store: Store, clock: Arc<dyn Clock>) -> Self {
        Self(BankBook::new(SqliteBanks::new(store), clock))
    }

    pub(crate) const fn book(&self) -> &BankBook<SqliteBanks> {
        &self.0
    }
}

fn to_port(error: BanksPortError) -> PortError {
    match error {
        BanksPortError::Busy(cause) => PortError::Busy(cause),
        BanksPortError::Failed(cause) => PortError::Failed(cause),
    }
}

fn to_accounts(refusal: BankRefusal) -> PortError {
    match refusal {
        BankRefusal::Port(error) | BankRefusal::Write(WriteError::Port(error)) => to_port(error),
        other => PortError::Failed(other.into()),
    }
}

const fn asked(asking: Asking) -> BanksAsking {
    BanksAsking::new(asking.owner(), asking.correlation())
}

fn linked(found: &BankProfile) -> LinkedBank {
    let bank_id = BankId::from(Uuid::from(found.key().bank_id()));
    let title = BankTitle::new(found.name().as_str().to_owned());
    let state = match found.state() {
        SavedState::Active => BankState::Active,
        SavedState::Archived => BankState::Archived,
    };
    LinkedBank::new(bank_id, title)
        .drawn(found.icon())
        .tinted(found.color())
        .standing(state)
}

impl BankDirectory for BookBanks {
    async fn find(&self, asking: Asking, bank_id: BankId) -> Result<Option<LinkedBank>, PortError> {
        let bank_id = SavedBankId::from(Uuid::from(bank_id));
        match self.0.get(Request::new(asked(asking), bank_id)).await {
            Ok(found) => Ok(Some(linked(&found))),
            Err(BankRefusal::Unknown) => Ok(None),
            Err(other) => Err(to_accounts(other)),
        }
    }

    async fn adopt(
        &self,
        asking: Asking,
        institution: &Institution,
    ) -> Result<LinkedBank, PortError> {
        let adopted = self.0.adopt(asked(asking), institution.as_str()).await;
        adopted.map(|found| linked(&found)).map_err(to_accounts)
    }
}
