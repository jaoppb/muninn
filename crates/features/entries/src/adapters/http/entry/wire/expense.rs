//! The JSON of requests and responses about expenses.

use muninn_shared::http::Failure;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{
    CardFacts, ChargeFields, ChargeInput, StandingFields, Unknown, annotated, id_of, note_of,
    tag_ids_of,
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
}

/// What explains it.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct DescriptionFields {
    place_id: String,
    #[schema(required = true)]
    note: Option<String>,
    tag_ids: Vec<String>,
}

impl ExpenseResource {
    pub(in crate::adapters::http::entry) fn new(
        found: &EntryProfile<ExpenseKind>,
        card: CardFacts,
    ) -> Result<Self, Failure> {
        let description = found.entry().details().description();
        Ok(Self {
            posting: ChargeFields::new(found, card)?,
            description: DescriptionFields {
                place_id: description.counterparty().to_string(),
                note: note_of(description),
                tag_ids: tag_ids_of(description),
            },
            standing: found.into(),
        })
    }
}

impl DescriptionInput {
    /// The description of an expense, before how it was paid.
    fn description(&self) -> Result<Description<ExpenseKind>, Failure> {
        let counterparty: PlaceId = id_of(&self.place_id, "placeId")?;
        let tag_ids = self.tag_ids.as_deref();
        annotated(
            Description::new(counterparty),
            self.note.as_deref(),
            tag_ids,
        )
    }
}

impl RegisterExpenseBody {
    /// What the expense says.
    pub(in crate::adapters::http::entry) fn details(
        &self,
    ) -> Result<EntryDetails<ExpenseKind>, Failure> {
        self.unknown.refuse()?;
        let posting = self.posting.posting()?;
        let description = self.posting.paying(self.description.description()?)?;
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
        let description = self.posting.paying(self.description.description()?)?;
        Ok(EntryDetails::new(posting, description))
    }
}
