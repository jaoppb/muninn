//! The JSON of requests and responses about expenses.

use muninn_shared::http::{Failure, MoneyAmount};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use muninn_shared::http::ErrorCode;

use super::{
    CardFacts, ChargeFields, ChargeInput, PaymentMethodBody, PaymentMethodInput, StandingFields,
    Unknown, annotated, id_of, method_of, note_of, tag_ids_of,
};
use crate::domain::{
    Description, EntryDetails, EntryProfile, ExpenseKind, PlaceId, Posting, RefundBalance,
};

/// What explains an expense, as sent.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct DescriptionInput {
    /// Where it was made.
    place_id: String,
    /// Up to 500 characters; absent for none.
    note: Option<String>,
    /// Up to 20 tags; absent for none.
    tag_ids: Option<Vec<String>>,
    /// How an account paid. Required for one, refused for a card.
    method: Option<PaymentMethodInput>,
}

/// A new expense.
#[derive(Deserialize, ToSchema)]
pub(in crate::adapters::http::entry) struct RegisterExpenseBody {
    /// A UUID v7 the client chose.
    #[serde(rename = "id")]
    pub(in crate::adapters::http::entry) entry_id: String,
    #[serde(flatten)]
    posting: ChargeInput,
    #[serde(flatten)]
    description: DescriptionInput,
    #[serde(flatten)]
    #[schema(ignore)]
    unknown: Unknown,
}

/// The new values of an expense. They replace all the old ones.
#[derive(Deserialize, ToSchema)]
pub(in crate::adapters::http::entry) struct AmendExpenseBody {
    #[serde(flatten)]
    posting: ChargeInput,
    #[serde(flatten)]
    description: DescriptionInput,
    /// The version the request saw, unless sent as `If-Match`.
    pub(in crate::adapters::http::entry) version: Option<u64>,
    #[serde(flatten)]
    #[schema(ignore)]
    unknown: Unknown,
}

/// An expense.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(in crate::adapters::http::entry) struct ExpenseResource {
    #[serde(flatten)]
    posting: ChargeFields,
    #[serde(flatten)]
    description: DescriptionFields,
    #[serde(flatten)]
    standing: StandingFields,
    #[serde(flatten)]
    refunds: RefundBalanceFields,
}

/// What was refunded of a card purchase.
#[derive(Serialize, ToSchema)]
struct RefundBalanceFields {
    /// The sum of its refunds that count, `null` for one paid from an account.
    #[schema(required = true)]
    refunded: Option<MoneyAmount>,
    /// What a refund of it would be accepted for now: `value` less `refunded`, zero once voided,
    /// `null` for one paid from an account.
    #[schema(required = true)]
    refundable: Option<MoneyAmount>,
}

impl From<Option<RefundBalance>> for RefundBalanceFields {
    fn from(balance: Option<RefundBalance>) -> Self {
        Self {
            refunded: balance.map(|found| found.refunded().into()),
            refundable: balance.map(|found| found.refundable().into()),
        }
    }
}

/// What explains it.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct DescriptionFields {
    place_id: String,
    #[schema(required = true)]
    note: Option<String>,
    tag_ids: Vec<String>,
    /// `null` for an entry recorded before methods.
    #[schema(required = true)]
    method: Option<PaymentMethodBody>,
}

impl ExpenseResource {
    pub(in crate::adapters::http::entry) fn new(
        found: &EntryProfile<ExpenseKind>,
        card: CardFacts,
    ) -> Self {
        let description = found.entry().details().description();
        Self {
            posting: ChargeFields::new(found, card.statement),
            description: DescriptionFields {
                place_id: description.counterparty().to_string(),
                note: note_of(description),
                tag_ids: tag_ids_of(description),
                method: method_of(description),
            },
            standing: found.into(),
            refunds: card.balance.into(),
        }
    }
}

impl DescriptionInput {
    /// The description of an expense with `posting`.
    fn description(&self, posting: &Posting) -> Result<Description<ExpenseKind>, Failure> {
        let counterparty: PlaceId = id_of(&self.place_id, "placeId")?;
        let tag_ids = self.tag_ids.as_deref();
        let description = annotated(
            Description::new(counterparty),
            self.note.as_deref(),
            tag_ids,
        )?;
        match (&self.method, posting.paid_from().card()) {
            (Some(method), None) => method.paying(description),
            (None, Some(_)) => Ok(description),
            (Some(_), Some(_)) => Err(ErrorCode::MethodNotAccepted.naming("method")),
            (None, None) => Err(ErrorCode::InvalidRequest.naming("method")),
        }
    }
}

impl RegisterExpenseBody {
    /// What the expense says.
    pub(in crate::adapters::http::entry) fn details(
        &self,
    ) -> Result<EntryDetails<ExpenseKind>, Failure> {
        self.unknown.refuse()?;
        let posting = self.posting.posting()?;
        let description = self.description.description(&posting)?;
        Ok(EntryDetails::new(posting, description))
    }
}

impl AmendExpenseBody {
    /// What the expense says now.
    pub(in crate::adapters::http::entry) fn details(
        &self,
    ) -> Result<EntryDetails<ExpenseKind>, Failure> {
        self.unknown.refuse()?;
        let posting = self.posting.posting()?;
        let description = self.description.description(&posting)?;
        Ok(EntryDetails::new(posting, description))
    }
}
