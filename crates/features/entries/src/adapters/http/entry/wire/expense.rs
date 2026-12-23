//! The JSON of requests and responses about expenses.

use muninn_shared::http::Failure;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{
    PaymentMethodBody, PaymentMethodInput, PostingFields, PostingInput, StandingFields, Unknown,
    annotated, id_of, method_of, note_of, tag_ids_of,
};
use crate::domain::{Description, EntryDetails, EntryProfile, ExpenseKind, PlaceId};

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
    /// How it was paid.
    method: PaymentMethodInput,
}

/// A new expense.
#[derive(Deserialize, ToSchema)]
pub(in crate::adapters::http::entry) struct RegisterExpenseBody {
    /// A UUID v7 the client chose.
    #[serde(rename = "id")]
    pub(in crate::adapters::http::entry) entry_id: String,
    #[serde(flatten)]
    posting: PostingInput,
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
    posting: PostingInput,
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
    posting: PostingFields,
    #[serde(flatten)]
    description: DescriptionFields,
    #[serde(flatten)]
    standing: StandingFields,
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

impl From<&EntryProfile<ExpenseKind>> for ExpenseResource {
    fn from(found: &EntryProfile<ExpenseKind>) -> Self {
        let description = found.entry().details().description();
        Self {
            posting: found.into(),
            description: DescriptionFields {
                place_id: description.counterparty().to_string(),
                note: note_of(description),
                tag_ids: tag_ids_of(description),
                method: method_of(description),
            },
            standing: found.into(),
        }
    }
}

impl DescriptionInput {
    fn description(&self) -> Result<Description<ExpenseKind>, Failure> {
        let counterparty: PlaceId = id_of(&self.place_id, "placeId")?;
        let tag_ids = self.tag_ids.as_deref();
        let description = annotated(
            Description::new(counterparty),
            self.note.as_deref(),
            tag_ids,
        )?;
        self.method.paying(description)
    }
}

impl RegisterExpenseBody {
    /// What the expense says.
    pub(in crate::adapters::http::entry) fn details(
        &self,
    ) -> Result<EntryDetails<ExpenseKind>, Failure> {
        self.unknown.refuse()?;
        let description = self.description.description()?;
        Ok(EntryDetails::new(self.posting.posting()?, description))
    }
}

impl AmendExpenseBody {
    /// What the expense says now.
    pub(in crate::adapters::http::entry) fn details(
        &self,
    ) -> Result<EntryDetails<ExpenseKind>, Failure> {
        self.unknown.refuse()?;
        let description = self.description.description()?;
        Ok(EntryDetails::new(self.posting.posting()?, description))
    }
}
