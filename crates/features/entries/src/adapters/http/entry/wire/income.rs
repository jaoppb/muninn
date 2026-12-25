//! The JSON of requests and responses about incomes.

use muninn_shared::http::Failure;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{
    PaymentMethodBody, PaymentMethodInput, PostingFields, PostingInput, StandingFields, Unknown,
    annotated, id_of, method_of, note_of, tag_ids_of,
};
use crate::domain::{Description, EntryDetails, EntryProfile, IncomeKind, SourceId};

/// What explains an income, as sent.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct IncomeDescriptionInput {
    /// Who paid it.
    source_id: String,
    /// Up to 500 characters; absent for none.
    note: Option<String>,
    /// Up to 20 tags; absent for none.
    tag_ids: Option<Vec<String>>,
    /// How it was paid; absent or `null` when not said.
    method: Option<PaymentMethodInput>,
}

/// A new income.
#[derive(Deserialize, ToSchema)]
pub(in crate::adapters::http::entry) struct RegisterIncomeBody {
    /// A UUID v7 the client chose.
    #[serde(rename = "id")]
    pub(in crate::adapters::http::entry) entry_id: String,
    #[serde(flatten)]
    posting: PostingInput,
    #[serde(flatten)]
    description: IncomeDescriptionInput,
    #[serde(flatten)]
    #[schema(ignore)]
    unknown: Unknown,
}

/// The new values of an income. They replace all the old ones.
#[derive(Deserialize, ToSchema)]
pub(in crate::adapters::http::entry) struct AmendIncomeBody {
    #[serde(flatten)]
    posting: PostingInput,
    #[serde(flatten)]
    description: IncomeDescriptionInput,
    #[serde(flatten)]
    #[schema(ignore)]
    unknown: Unknown,
}

/// An income.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(in crate::adapters::http::entry) struct IncomeResource {
    #[serde(flatten)]
    posting: PostingFields,
    #[serde(flatten)]
    description: IncomeDescriptionFields,
    #[serde(flatten)]
    standing: StandingFields,
}

/// What explains it.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct IncomeDescriptionFields {
    source_id: String,
    #[schema(required = true)]
    note: Option<String>,
    tag_ids: Vec<String>,
    /// `null` for an income that does not say how it was paid.
    #[schema(required = true)]
    method: Option<PaymentMethodBody>,
}

impl From<&EntryProfile<IncomeKind>> for IncomeResource {
    fn from(found: &EntryProfile<IncomeKind>) -> Self {
        let description = found.entry().details().description();
        Self {
            posting: found.into(),
            description: IncomeDescriptionFields {
                source_id: description.counterparty().to_string(),
                note: note_of(description),
                tag_ids: tag_ids_of(description),
                method: method_of(description),
            },
            standing: found.into(),
        }
    }
}

impl IncomeDescriptionInput {
    fn description(&self) -> Result<Description<IncomeKind>, Failure> {
        let counterparty: SourceId = id_of(&self.source_id, "sourceId")?;
        let tag_ids = self.tag_ids.as_deref();
        let description = annotated(
            Description::new(counterparty),
            self.note.as_deref(),
            tag_ids,
        )?;
        match &self.method {
            Some(method) => method.paying(description, "method"),
            None => Ok(description),
        }
    }
}

impl RegisterIncomeBody {
    /// What the income says.
    pub(in crate::adapters::http::entry) fn details(
        &self,
    ) -> Result<EntryDetails<IncomeKind>, Failure> {
        self.unknown.refuse()?;
        let description = self.description.description()?;
        Ok(EntryDetails::new(self.posting.posting()?, description))
    }
}

impl AmendIncomeBody {
    /// What the income says now.
    pub(in crate::adapters::http::entry) fn details(
        &self,
    ) -> Result<EntryDetails<IncomeKind>, Failure> {
        self.unknown.refuse()?;
        let description = self.description.description()?;
        Ok(EntryDetails::new(self.posting.posting()?, description))
    }
}
