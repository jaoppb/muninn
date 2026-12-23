//! The JSON of answers about transfers.

use axum::Json;
use axum::http::header;
use axum::response::{AppendHeaders, IntoResponse};
use muninn_shared::http::{MoneyAmount, etag};
use serde::Serialize;
use utoipa::ToSchema;

use super::list::cursor;
use crate::application::TransferPage;
use crate::domain::{Annotation, Movement, TransferProfile, TransferState};

/// What moved, as answered.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct MovementFields {
    source_account_id: String,
    destination_account_id: String,
    value: MoneyAmount,
    /// `YYYY-MM-DD`.
    date: String,
}

/// What explains it, as answered.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct AnnotationFields {
    #[schema(required = true)]
    note: Option<String>,
    tag_ids: Vec<String>,
}

/// Serializes the state as the boolean `voided`.
mod voided_flag {
    use serde::Serializer;

    use crate::domain::TransferState;

    pub(super) fn serialize<S: Serializer>(
        state: impl std::borrow::Borrow<TransferState>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.serialize_bool(*state.borrow() == TransferState::Voided)
    }
}

/// Where the transfer stands.
#[derive(Serialize, ToSchema)]
pub(super) struct StandingFields {
    /// A voided transfer keeps its values and moves nothing.
    #[serde(rename = "voided", serialize_with = "voided_flag::serialize")]
    #[schema(value_type = bool)]
    state: TransferState,
    version: u64,
}

/// A transfer.
#[derive(Serialize, ToSchema)]
pub(super) struct TransferResource {
    #[serde(rename = "id")]
    transfer_id: String,
    #[serde(flatten)]
    movement: MovementFields,
    #[serde(flatten)]
    annotation: AnnotationFields,
    #[serde(flatten)]
    standing: StandingFields,
}

fn moved(movement: &Movement) -> MovementFields {
    MovementFields {
        source_account_id: movement.route().source().to_string(),
        destination_account_id: movement.route().destination().to_string(),
        value: movement.amount().money().into(),
        date: movement.date().to_string(),
    }
}

fn annotated(annotation: &Annotation) -> AnnotationFields {
    AnnotationFields {
        note: annotation.note().map(|note| note.as_str().to_owned()),
        tag_ids: annotation
            .tags()
            .iter()
            .map(|tag| tag.to_string())
            .collect(),
    }
}

impl From<&TransferProfile> for TransferResource {
    fn from(found: &TransferProfile) -> Self {
        let details = found.transfer().details();
        Self {
            transfer_id: found.key().transfer_id().to_string(),
            movement: moved(details.movement()),
            annotation: annotated(details.annotation()),
            standing: StandingFields {
                state: found.transfer().state(),
                version: found.version().get().get(),
            },
        }
    }
}

/// A page of transfers, newest date first.
#[derive(Serialize, ToSchema)]
pub(super) struct TransferList {
    items: Vec<TransferResource>,
    /// The `cursor` of the next page, `null` on the last one.
    #[schema(required = true)]
    next: Option<String>,
}

impl From<&TransferPage> for TransferList {
    fn from(page: &TransferPage) -> Self {
        Self {
            items: page.items().iter().map(TransferResource::from).collect(),
            next: page.next().map(cursor::write),
        }
    }
}

/// A transfer as the answer to a request for it, with its `ETag`.
pub(super) fn answer(found: &TransferProfile) -> impl IntoResponse + use<> {
    let headers = AppendHeaders([(header::ETAG, etag(found.version()))]);
    (headers, Json(TransferResource::from(found)))
}
