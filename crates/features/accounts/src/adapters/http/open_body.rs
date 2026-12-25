//! The body of `POST /accounts`.

use muninn_core::Uuid;
use muninn_core::money::Money;
use muninn_shared::http::{ErrorCode, Failure, LookInput};
use serde::Deserialize;
use utoipa::ToSchema;

use super::unknown::Unknown;
use super::wire::{OpeningInput, name, opening};
use crate::domain::{AccountBank, AccountDetails, BankId};

/// What a new account is told apart by.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct NewAccountLabels {
    /// 1 to 100 characters.
    name: String,
    /// The id of one of the person's active banks.
    bank_id: String,
    /// What to draw the account with.
    look: Option<LookInput>,
}

/// A new bank account.
#[derive(Deserialize, ToSchema)]
pub(super) struct OpenAccountBody {
    /// A UUID v7 the client chose.
    #[serde(rename = "id")]
    pub(super) account_id: String,
    #[serde(flatten)]
    labels: NewAccountLabels,
    opening: OpeningInput,
    #[serde(flatten)]
    #[schema(ignore)]
    unknown: Unknown,
}

impl OpenAccountBody {
    /// What the account is opened with.
    pub(super) fn details(&self) -> Result<AccountDetails, Failure> {
        self.unknown.refuse()?;
        let labels = &self.labels;
        let bank_id = Uuid::parse_str(&labels.bank_id)
            .map_err(|_| ErrorCode::InvalidRequest.naming("bankId"))?;
        let bank = AccountBank::Saved(BankId::from(bank_id));
        let balance = Money::try_from(&self.opening.balance);
        let opening = opening(balance, &self.opening.date)?;
        let details = AccountDetails::new(name(&labels.name)?, bank, opening);
        let asked = labels.look.as_ref();
        let details = details.drawn(asked.map(LookInput::icon).transpose()?.flatten());
        Ok(details.tinted(asked.map(LookInput::color).transpose()?.flatten()))
    }
}
