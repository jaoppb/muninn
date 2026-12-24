//! What the slice `cards` asks the slice `banks`.

use muninn_banks::application::{Asking as BanksAsking, BankRefusal, Request, WriteError};
use muninn_banks::domain::{
    BankId as SavedBankId, BankProfile, BankState as SavedState, KnownBank,
};
use muninn_cards::application::{Asking, CardBanks, LinkedBank, LinkedProduct, PortError};
use muninn_cards::domain::{BankId, BankState, BankTitle, ProductKey};
use muninn_core::Uuid;

use crate::bank_directory::BookBanks;

fn to_cards(refusal: BankRefusal) -> PortError {
    use muninn_banks::application::PortError as Saved;
    match refusal {
        BankRefusal::Port(error) | BankRefusal::Write(WriteError::Port(error)) => match error {
            Saved::Busy(cause) => PortError::Busy(cause),
            Saved::Failed(cause) => PortError::Failed(cause),
        },
        other => PortError::Failed(other.into()),
    }
}

/// The card products of the known bank it was made from, none for one the person typed.
fn products(found: &BankProfile) -> Result<Vec<LinkedProduct>, PortError> {
    let known = found.bank().details().known();
    let offered = known.map_or(&[][..], KnownBank::products);
    let linked = offered.iter().map(|product| {
        let key = ProductKey::parse(product.key());
        let key = key.map_err(|error| PortError::Failed(error.into()))?;
        let title = BankTitle::new(product.name().to_owned());
        Ok(LinkedProduct::new(key, title))
    });
    linked.collect()
}

fn linked(found: &BankProfile) -> Result<LinkedBank, PortError> {
    let bank_id = BankId::from(Uuid::from(found.key().bank_id()));
    let title = BankTitle::new(found.name().as_str().to_owned());
    let state = match found.state() {
        SavedState::Active => BankState::Active,
        SavedState::Archived => BankState::Archived,
    };
    let bank = LinkedBank::new(bank_id, title).drawn(found.icon());
    let bank = bank.tinted(found.color());
    let bank = bank.tinted(found.color());
    Ok(bank.standing(state).offering(products(found)?))
}

impl CardBanks for BookBanks {
    async fn find(&self, asking: Asking, bank_id: BankId) -> Result<Option<LinkedBank>, PortError> {
        let asking = BanksAsking::new(asking.owner(), asking.correlation());
        let bank_id = SavedBankId::from(Uuid::from(bank_id));
        match self.book().get(Request::new(asking, bank_id)).await {
            Ok(found) => linked(&found).map(Some),
            Err(BankRefusal::Unknown) => Ok(None),
            Err(other) => Err(to_cards(other)),
        }
    }
}
