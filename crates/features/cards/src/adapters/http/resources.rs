//! The JSON of responses.

use axum::Json;
use axum::http::header;
use axum::response::{AppendHeaders, IntoResponse};
use muninn_core::icon::Icon;
use muninn_core::money::Money;
use muninn_shared::http::{IconKey, MoneyAmount, etag};
use serde::Serialize;
use utoipa::ToSchema;

use crate::domain::{CardProfile, CardState, CreditCardId};

/// Which card it is.
#[derive(Serialize, ToSchema)]
pub(super) struct CardIdentity {
    #[serde(rename = "id")]
    card_id: String,
    name: String,
    issuer: String,
    /// What a card with no icon of its own is drawn as.
    #[schema(required = true, value_type = Option<IconKey>)]
    icon: Option<&'static str>,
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
    /// The limit less every purchase on the card; below zero when they exceed it.
    #[serde(rename = "availableLimit")]
    available: MoneyAmount,
}

/// A card with what it can still spend.
pub(super) struct Shown {
    profile: CardProfile,
    available: Money,
}

impl Shown {
    pub(super) const fn new(profile: CardProfile, available: Money) -> Self {
        Self { profile, available }
    }

    pub(super) const fn profile(&self) -> &CardProfile {
        &self.profile
    }
}

impl From<&Shown> for CardResource {
    fn from(shown: &Shown) -> Self {
        let profile = shown.profile();
        let details = profile.card().details();
        Self {
            identity: CardIdentity {
                card_id: profile.key().card_id().to_string(),
                name: details.name().as_str().to_owned(),
                issuer: details.issuer().as_str().to_owned(),
                icon: profile.card().icon().map(Icon::key),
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
            available: shown.available.into(),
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

impl CardList {
    pub(super) fn new(items: &[Shown], next: Option<CreditCardId>) -> Self {
        Self {
            items: items.iter().map(CardResource::from).collect(),
            next: next.map(|card_id| card_id.to_string()),
        }
    }
}

/// A card as the answer to a request for it, with its `ETag`.
pub(super) fn answer(found: &Shown) -> impl IntoResponse + use<> {
    let headers = AppendHeaders([(header::ETAG, etag(found.profile().version()))]);
    (headers, Json(CardResource::from(found)))
}
