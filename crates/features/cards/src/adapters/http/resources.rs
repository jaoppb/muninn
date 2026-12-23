//! The JSON of responses.

use axum::Json;
use axum::http::header;
use axum::response::{AppendHeaders, IntoResponse};
use muninn_shared::http::{MoneyAmount, etag};
use serde::Serialize;
use utoipa::ToSchema;

use crate::application::Page;
use crate::domain::{CardProfile, CardState};

/// Which card it is.
#[derive(Serialize, ToSchema)]
pub(super) struct CardIdentity {
    #[serde(rename = "id")]
    card_id: String,
    name: String,
    issuer: String,
}

/// The limit and the statement days.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct CardTerms {
    limit: MoneyAmount,
    closing_day: u8,
    due_day: u8,
}

/// Serializes the state as the boolean `archived`.
mod archived_flag {
    use serde::Serializer;

    use crate::domain::CardState;

    pub(super) fn serialize<S: Serializer>(
        state: impl std::borrow::Borrow<CardState>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.serialize_bool(*state.borrow() == CardState::Archived)
    }
}

/// Where the card stands.
#[derive(Serialize, ToSchema)]
pub(super) struct CardStanding {
    /// An archived card keeps its history and takes no change.
    #[serde(rename = "archived", serialize_with = "archived_flag::serialize")]
    #[schema(value_type = bool)]
    state: CardState,
    version: u64,
}

/// A credit card.
#[derive(Serialize, ToSchema)]
pub(super) struct CardResource {
    #[serde(flatten)]
    identity: CardIdentity,
    #[serde(flatten)]
    terms: CardTerms,
    #[serde(flatten)]
    standing: CardStanding,
}

impl From<&CardProfile> for CardResource {
    fn from(profile: &CardProfile) -> Self {
        let details = profile.card().details();
        Self {
            identity: CardIdentity {
                card_id: profile.key().card_id().to_string(),
                name: details.name().as_str().to_owned(),
                issuer: details.issuer().as_str().to_owned(),
            },
            terms: CardTerms {
                limit: details.limit().money().into(),
                closing_day: details.cycle().closing().get(),
                due_day: details.cycle().due().get(),
            },
            standing: CardStanding {
                state: profile.card().state(),
                version: profile.version().get().get(),
            },
        }
    }
}

/// A page of cards, newest first.
#[derive(Serialize, ToSchema)]
pub(super) struct CardList {
    items: Vec<CardResource>,
    /// The `cursor` of the next page, `null` on the last one.
    #[schema(required = true)]
    next: Option<String>,
}

impl From<&Page<CardProfile>> for CardList {
    fn from(page: &Page<CardProfile>) -> Self {
        Self {
            items: page.items().iter().map(CardResource::from).collect(),
            next: page.next().map(|card_id| card_id.to_string()),
        }
    }
}

/// A card as the answer to a request for it, with its `ETag`.
pub(super) fn answer(found: &CardProfile) -> impl IntoResponse + use<> {
    let headers = AppendHeaders([(header::ETAG, etag(found.version()))]);
    (headers, Json(CardResource::from(found)))
}
