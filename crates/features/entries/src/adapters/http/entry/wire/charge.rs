//! What moves money on an expense, which an account or a card paid.

use muninn_shared::http::{Failure, MoneyAmount, MoneyInput};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::paid_body::PaidFromBody;
use super::paid_from::PaidFromInput;
use super::{CardFacts, amount_of, day_of};
use crate::domain::{Description, EntryProfile, ExpenseKind, Posting};

/// What moves money on an expense, as sent.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct ChargeInput {
    /// Above zero, in the currency of the account or card.
    value: MoneyInput,
    /// `YYYY-MM-DD`.
    date: String,
    /// The bank account or credit card that paid.
    paid_from: PaidFromInput,
}

impl ChargeInput {
    pub(super) fn posting(&self) -> Result<Posting, Failure> {
        let (amount, date) = (amount_of(&self.value)?, day_of(&self.date)?);
        self.paid_from.placed(amount, date)
    }

    /// `description` with how the account paid.
    pub(super) fn paying(
        &self,
        description: Description<ExpenseKind>,
    ) -> Result<Description<ExpenseKind>, Failure> {
        self.paid_from.paying(description)
    }
}

/// What moves money on an expense.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct ChargeFields {
    #[serde(rename = "id")]
    entry_id: String,
    value: MoneyAmount,
    /// `YYYY-MM-DD`.
    date: String,
    paid_from: PaidFromBody,
}

impl ChargeFields {
    pub(super) fn new(found: &EntryProfile<ExpenseKind>, card: CardFacts) -> Result<Self, Failure> {
        let details = found.entry().details();
        let posting = details.posting();
        Ok(Self {
            entry_id: found.key().entry_id().to_string(),
            value: posting.amount().money().into(),
            date: posting.date().to_string(),
            paid_from: PaidFromBody::new(posting, details.description(), card)?,
        })
    }
}
