//! The JSON of responses.

use axum::Json;
use axum::http::header;
use axum::response::{AppendHeaders, IntoResponse};
use muninn_core::money::Money;
use muninn_shared::http::{InstallmentRefundKey, LookResource, MoneyAmount, Timestamp, etag};
use serde::Serialize;
use utoipa::ToSchema;

use crate::application::LinkedBank;
use crate::domain::{BankState, CardProfile, CreditCardId, ProductKey};

/// Which card it is.
#[derive(Serialize, ToSchema)]
pub(super) struct CardIdentity {
    #[serde(rename = "id")]
    card_id: String,
    name: String,
    /// What a card with no icon of its own is drawn as; without it, the bank's.
    #[serde(flatten)]
    look: LookResource,
    #[serde(flatten)]
    issue: CardIssue,
}

/// The bank of a card, as it is now.
#[derive(Serialize, ToSchema)]
pub(super) struct CardBankResource {
    #[serde(rename = "id")]
    bank_id: String,
    name: String,
    #[serde(flatten)]
    look: LookResource,
    /// When it was archived, `null` while it is not.
    #[serde(rename = "archivedAt")]
    #[schema(required = true)]
    archived_at: Option<Timestamp>,
}

/// A card product of its bank.
#[derive(Serialize, ToSchema)]
pub(super) struct CardProductOfCard {
    key: String,
    /// Its brand name, never translated.
    name: String,
}

/// Where the card is from.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct CardIssue {
    bank: CardBankResource,
    #[schema(required = true)]
    product: Option<CardProductOfCard>,
    #[schema(required = true)]
    last_four: Option<String>,
}

/// The limit and the statement days.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct CardTerms {
    limit: MoneyAmount,
    closing_day: u8,
    due_day: u8,
    /// What a refund of an installment purchase does unless the refund says.
    installment_refund: InstallmentRefundKey,
}

/// Where the card stands.
#[derive(Serialize, ToSchema)]
pub(super) struct CardStanding {
    /// When it was archived, `null` while it is not. An archived card keeps its history and takes
    /// no change.
    #[serde(rename = "archivedAt")]
    #[schema(required = true)]
    archived_at: Option<Timestamp>,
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

/// A card with what it can still spend and the bank it is of.
pub(super) struct Shown {
    profile: CardProfile,
    available: Money,
    bank: LinkedBank,
}

impl Shown {
    pub(super) const fn new(profile: CardProfile, available: Money, bank: LinkedBank) -> Self {
        Self {
            profile,
            available,
            bank,
        }
    }

    pub(super) const fn profile(&self) -> &CardProfile {
        &self.profile
    }
}

fn bank_resource(bank: &LinkedBank) -> CardBankResource {
    CardBankResource {
        bank_id: bank.bank_id().to_string(),
        name: bank.title().as_str().to_owned(),
        look: bank.look().into(),
        archived_at: match bank.state() {
            BankState::Active => None,
            BankState::Archived(since) => Some(since.into()),
        },
    }
}

/// The product under `key`: keys are kept forever, so the bank still offers it.
fn product_resource(bank: &LinkedBank, key: &ProductKey) -> Option<CardProductOfCard> {
    bank.product(key).map(|found| CardProductOfCard {
        key: found.key().as_str().to_owned(),
        name: found.title().as_str().to_owned(),
    })
}

fn issue(shown: &Shown) -> CardIssue {
    let held = shown.profile.card().details().bank();
    CardIssue {
        bank: bank_resource(&shown.bank),
        product: held
            .product()
            .and_then(|key| product_resource(&shown.bank, key)),
        last_four: held.last_four().map(|digits| digits.as_str().to_owned()),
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
                look: profile.card().look().into(),
                issue: issue(shown),
            },
            terms: CardTerms {
                limit: details.limit().money().into(),
                closing_day: details.cycle().closing().get(),
                due_day: details.cycle().due().get(),
                installment_refund: profile.card().installment_refund().into(),
            },
            standing: CardStanding {
                archived_at: profile.archived_at().map(Timestamp::from),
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
