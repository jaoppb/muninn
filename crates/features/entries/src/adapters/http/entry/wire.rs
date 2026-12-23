//! The JSON of requests and responses about expenses.

use muninn_core::money::Money;
use muninn_shared::http::{ErrorCode, Failure, MoneyAmount, MoneyInput};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use utoipa::ToSchema;

use super::super::wire::item_id;
use crate::domain::{
    Amount, Description, EntryDetails, EntryProfile, EntryState, ExpenseKind, Note, PlaceId,
    Posting, TagId, TagSet,
};

/// What moves the balance, as sent.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct PostingInput {
    /// Above zero, in the currency of the account.
    value: MoneyInput,
    /// `YYYY-MM-DD`.
    date: String,
    /// The bank account that paid.
    account_id: String,
}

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

/// The fields a body holds that the API does not know. `deny_unknown_fields` does not work with
/// `flatten`, so they are collected and refused.
#[derive(Default, Deserialize)]
pub(super) struct Unknown(Map<String, Value>);

/// A new expense.
#[derive(Deserialize, ToSchema)]
pub(super) struct RegisterExpenseBody {
    /// A UUID v7 the client chose.
    #[serde(rename = "id")]
    pub(super) entry_id: String,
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
pub(super) struct AmendExpenseBody {
    #[serde(flatten)]
    posting: PostingInput,
    #[serde(flatten)]
    description: DescriptionInput,
    /// The version the request saw, unless sent as `If-Match`.
    pub(super) version: Option<u64>,
    #[serde(flatten)]
    #[schema(ignore)]
    unknown: Unknown,
}

/// An expense.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct ExpenseResource {
    #[serde(flatten)]
    posting: PostingFields,
    #[serde(flatten)]
    description: DescriptionFields,
    #[serde(flatten)]
    standing: StandingFields,
}

/// What moves the balance.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct PostingFields {
    #[serde(rename = "id")]
    entry_id: String,
    value: MoneyAmount,
    /// `YYYY-MM-DD`.
    date: String,
    account_id: String,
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

/// Serializes the state as the boolean `voided`.
mod voided_flag {
    use serde::Serializer;

    use crate::domain::EntryState;

    pub(super) fn serialize<S: Serializer>(
        state: impl std::borrow::Borrow<EntryState>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.serialize_bool(*state.borrow() == EntryState::Voided)
    }
}

/// Where the expense stands.
#[derive(Serialize, ToSchema)]
pub(super) struct StandingFields {
    /// A voided expense keeps its values and counts nowhere.
    #[serde(rename = "voided", serialize_with = "voided_flag::serialize")]
    #[schema(value_type = bool)]
    state: EntryState,
    version: u64,
}

impl From<&EntryProfile<ExpenseKind>> for ExpenseResource {
    fn from(found: &EntryProfile<ExpenseKind>) -> Self {
        let details = found.entry().details();
        let (posting, description) = (details.posting(), details.description());
        Self {
            posting: PostingFields {
                entry_id: found.key().entry_id().to_string(),
                value: posting.amount().money().into(),
                date: posting.date().to_string(),
                account_id: posting.account().to_string(),
            },
            description: DescriptionFields {
                place_id: description.counterparty().to_string(),
                note: description.note().map(|note| note.as_str().to_owned()),
                tag_ids: description
                    .tags()
                    .iter()
                    .map(|tag| tag.to_string())
                    .collect(),
            },
            standing: StandingFields {
                state: found.entry().state(),
                version: found.version().get().get(),
            },
        }
    }
}

/// The id in `text`, or the refusal of `field`.
fn id_of<I: From<muninn_core::Uuid>>(text: &str, field: &str) -> Result<I, Failure> {
    item_id(text).ok_or_else(|| ErrorCode::InvalidRequest.naming(field))
}

impl Unknown {
    fn refuse(&self) -> Result<(), Failure> {
        let first = self.0.keys().next();
        first.map_or(Ok(()), |name| Err(ErrorCode::InvalidRequest.naming(name)))
    }
}

impl PostingInput {
    fn posting(&self) -> Result<Posting, Failure> {
        let money = Money::try_from(&self.value);
        let money = money.map_err(|_| ErrorCode::UnknownCurrency.naming("value"))?;
        let amount = Amount::new(money).map_err(|_| ErrorCode::InvalidAmount.naming("value"))?;
        let date = self.date.parse();
        let date = date.map_err(|_| ErrorCode::InvalidRequest.naming("date"))?;
        let account = id_of(&self.account_id, "accountId")?;
        Ok(Posting::new(amount, date, account))
    }
}

impl DescriptionInput {
    fn description(&self) -> Result<Description<ExpenseKind>, Failure> {
        let place: PlaceId = id_of(&self.place_id, "placeId")?;
        let note = self.note.as_deref().map(Note::parse).transpose();
        let note = note.map_err(|_| ErrorCode::InvalidNote.naming("note"))?;
        let sent = self.tag_ids.iter().flatten();
        let tags = sent.map(|text| id_of::<TagId>(text, "tagIds"));
        let tags = TagSet::new(tags.collect::<Result<Vec<_>, _>>()?);
        let tags = tags.map_err(|_| ErrorCode::TooManyTags.naming("tagIds"))?;
        Ok(Description::new(place).noted(note.flatten()).tagged(tags))
    }
}

impl RegisterExpenseBody {
    /// What the expense says.
    pub(super) fn details(&self) -> Result<EntryDetails<ExpenseKind>, Failure> {
        self.unknown.refuse()?;
        let description = self.description.description()?;
        Ok(EntryDetails::new(self.posting.posting()?, description))
    }
}

impl AmendExpenseBody {
    /// What the expense says now.
    pub(super) fn details(&self) -> Result<EntryDetails<ExpenseKind>, Failure> {
        self.unknown.refuse()?;
        let description = self.description.description()?;
        Ok(EntryDetails::new(self.posting.posting()?, description))
    }
}
