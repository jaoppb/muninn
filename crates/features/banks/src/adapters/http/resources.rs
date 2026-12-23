//! The JSON of answers.

use axum::Json;
use axum::http::header;
use axum::response::{AppendHeaders, IntoResponse};
use muninn_core::icon::Icon;
use muninn_shared::http::{IconKey, etag};
use serde::Serialize;
use utoipa::ToSchema;

use crate::application::Page;
use crate::domain::{BankProfile, BankState, CardProduct, KnownBank};

/// A card product of a known bank.
#[derive(Serialize, ToSchema)]
pub(super) struct CardProductResource {
    /// Stable, unique within its bank.
    key: &'static str,
    /// Its brand name, never translated.
    name: &'static str,
}

impl From<&CardProduct> for CardProductResource {
    fn from(product: &CardProduct) -> Self {
        Self {
            key: product.key(),
            name: product.name(),
        }
    }
}

fn archived<S: serde::Serializer>(
    state: impl std::borrow::Borrow<BankState>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_bool(*state.borrow() == BankState::Archived)
}

/// Which bank it is.
#[derive(Serialize, ToSchema)]
pub(super) struct BankIdentity {
    #[serde(rename = "id")]
    bank_id: String,
    name: String,
    #[schema(required = true, value_type = Option<IconKey>)]
    icon: Option<&'static str>,
}

/// What a bank has from the catalogue of the known ones.
#[derive(Serialize, ToSchema)]
pub(super) struct BankOrigin {
    /// The key of the known bank it was made from, `null` for one the person typed.
    #[schema(required = true)]
    known: Option<&'static str>,
    /// The card products it issues, empty for a bank the person typed.
    products: Vec<CardProductResource>,
}

/// Where the bank stands.
#[derive(Serialize, ToSchema)]
pub(super) struct BankStanding {
    /// An archived bank is not offered for new accounts and cards.
    #[serde(rename = "archived", serialize_with = "archived")]
    #[schema(value_type = bool)]
    state: BankState,
    version: u64,
}

/// A bank.
#[derive(Serialize, ToSchema)]
pub(super) struct BankResource {
    #[serde(flatten)]
    identity: BankIdentity,
    #[serde(flatten)]
    origin: BankOrigin,
    #[serde(flatten)]
    standing: BankStanding,
}

fn identity(bank: &BankProfile) -> BankIdentity {
    BankIdentity {
        bank_id: bank.key().bank_id().to_string(),
        name: bank.name().as_str().to_owned(),
        icon: bank.icon().map(Icon::key),
    }
}

fn origin(bank: &BankProfile) -> BankOrigin {
    let products = bank.known().map_or(&[][..], KnownBank::products);
    BankOrigin {
        known: bank.known().map(KnownBank::key),
        products: products.iter().map(CardProductResource::from).collect(),
    }
}

impl From<&BankProfile> for BankResource {
    fn from(bank: &BankProfile) -> Self {
        Self {
            identity: identity(bank),
            origin: origin(bank),
            standing: BankStanding {
                state: bank.state(),
                version: bank.version().get().get(),
            },
        }
    }
}

/// A page of banks, A to Z.
#[derive(Serialize, ToSchema)]
pub(super) struct BankList {
    items: Vec<BankResource>,
    /// The `cursor` of the next page, `null` on the last one.
    #[schema(required = true)]
    next: Option<String>,
}

impl From<&Page> for BankList {
    fn from(page: &Page) -> Self {
        Self {
            items: page.items().iter().map(BankResource::from).collect(),
            next: page.next().map(|bank_id| bank_id.to_string()),
        }
    }
}

/// A bank as the answer to a request for it, with its `ETag`.
pub(super) fn answer(bank: &BankProfile) -> impl IntoResponse + use<> {
    let headers = AppendHeaders([(header::ETAG, etag(bank.version()))]);
    (headers, Json(BankResource::from(bank)))
}
