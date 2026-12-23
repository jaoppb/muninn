//! The JSON of requests about transfers.

use muninn_core::Uuid;
use muninn_core::money::Money;
use muninn_shared::http::{ErrorCode, Failure, MoneyInput};
use serde::Deserialize;
use serde_json::{Map, Value};
use utoipa::ToSchema;

use super::super::wire::account_id;
use crate::domain::{
    Annotation, BankAccountId, Movement, Note, Route, TagId, TagSet, TransferAmount,
    TransferDetails,
};

/// The accounts, value and day of a transfer, as sent.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct MovementInput {
    /// The account the money leaves.
    source_account_id: String,
    /// The account it enters, another one.
    destination_account_id: String,
    /// Above zero, in the currency of both accounts.
    value: MoneyInput,
    /// `YYYY-MM-DD`.
    date: String,
}

/// What explains a transfer, as sent.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct AnnotationInput {
    /// Up to 500 characters; absent for none.
    note: Option<String>,
    /// Up to 20 tags; absent for none.
    tag_ids: Option<Vec<String>>,
}

/// The fields a body holds that the API does not know. `deny_unknown_fields` does not work with
/// `flatten`, so they are collected and refused.
#[derive(Default, Deserialize)]
pub(super) struct Unknown(Map<String, Value>);

/// A new transfer.
#[derive(Deserialize, ToSchema)]
pub(super) struct RegisterTransferBody {
    /// A UUID v7 the client chose.
    #[serde(rename = "id")]
    pub(super) transfer_id: String,
    #[serde(flatten)]
    movement: MovementInput,
    #[serde(flatten)]
    annotation: AnnotationInput,
    #[serde(flatten)]
    #[schema(ignore)]
    unknown: Unknown,
}

/// The new values of a transfer. They replace all the old ones.
#[derive(Deserialize, ToSchema)]
pub(super) struct AmendTransferBody {
    #[serde(flatten)]
    movement: MovementInput,
    #[serde(flatten)]
    annotation: AnnotationInput,
    /// The version the request saw, unless sent as `If-Match`.
    pub(super) version: Option<u64>,
    #[serde(flatten)]
    #[schema(ignore)]
    unknown: Unknown,
}

/// The version an action on a transfer saw.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct TransferVersionBody {
    /// The version the request saw, unless sent as `If-Match`.
    pub(super) version: Option<u64>,
}

/// The id in `text`, which must be a UUID v7.
pub(super) fn id_in<I: From<Uuid>>(text: &str) -> Option<I> {
    let parsed = Uuid::parse_str(text).ok();
    parsed
        .filter(|uuid| uuid.get_version_num() == 7)
        .map(I::from)
}

fn account_in(text: &str, field: &str) -> Result<BankAccountId, Failure> {
    account_id(text).ok_or_else(|| ErrorCode::InvalidRequest.naming(field))
}

impl Unknown {
    fn refuse(&self) -> Result<(), Failure> {
        let first = self.0.keys().next();
        first.map_or(Ok(()), |name| Err(ErrorCode::InvalidRequest.naming(name)))
    }
}

impl MovementInput {
    fn route(&self) -> Result<Route, Failure> {
        let source = account_in(&self.source_account_id, "sourceAccountId")?;
        let destination = account_in(&self.destination_account_id, "destinationAccountId")?;
        Route::new(source, destination)
            .map_err(|_| ErrorCode::SameAccount.naming("destinationAccountId"))
    }

    fn movement(&self) -> Result<Movement, Failure> {
        let money = Money::try_from(&self.value);
        let money = money.map_err(|_| ErrorCode::UnknownCurrency.naming("value"))?;
        let amount =
            TransferAmount::new(money).map_err(|_| ErrorCode::InvalidAmount.naming("value"))?;
        let date = self.date.parse();
        let date = date.map_err(|_| ErrorCode::InvalidRequest.naming("date"))?;
        Ok(Movement::new(self.route()?, amount, date))
    }
}

impl AnnotationInput {
    fn annotation(&self) -> Result<Annotation, Failure> {
        let note = self.note.as_deref().map(Note::parse).transpose();
        let note = note.map_err(|_| ErrorCode::InvalidNote.naming("note"))?;
        let sent = self.tag_ids.iter().flatten();
        let unreadable = || ErrorCode::InvalidRequest.naming("tagIds");
        let tags = sent.map(|text| id_in::<TagId>(text).ok_or_else(unreadable));
        let tags = TagSet::new(tags.collect::<Result<Vec<_>, _>>()?);
        let tags = tags.map_err(|_| ErrorCode::TooManyTags.naming("tagIds"))?;
        Ok(Annotation::new(note.flatten(), tags))
    }
}

impl RegisterTransferBody {
    /// What the transfer says.
    pub(super) fn details(&self) -> Result<TransferDetails, Failure> {
        self.unknown.refuse()?;
        let movement = self.movement.movement()?;
        Ok(TransferDetails::new(
            movement,
            self.annotation.annotation()?,
        ))
    }
}

impl AmendTransferBody {
    /// What the transfer says now.
    pub(super) fn details(&self) -> Result<TransferDetails, Failure> {
        self.unknown.refuse()?;
        let movement = self.movement.movement()?;
        Ok(TransferDetails::new(
            movement,
            self.annotation.annotation()?,
        ))
    }
}
