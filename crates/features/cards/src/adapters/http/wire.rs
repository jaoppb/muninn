//! The JSON and the query of requests and responses.

use axum::Json;
use axum::http::header;
use axum::response::{AppendHeaders, IntoResponse};
use muninn_core::Uuid;
use muninn_core::money::Money;
use muninn_shared::http::{ErrorCode, Failure, MoneyAmount, MoneyInput, etag};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::application::{Page, PageQuery, PageSize};
use crate::domain::{
    CardDetails, CardLabels, CardName, CardProfile, CardState, CreditCardId, CreditLimit, Cycle,
    DayOfMonth, Issuer,
};

/// A new credit card.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct RegisterCardBody {
    /// A UUID v7 the client chose.
    #[serde(rename = "id")]
    pub(super) card_id: String,
    /// 1 to 100 characters.
    name: String,
    /// The bank or company, 1 to 100 characters.
    issuer: String,
    /// Above zero.
    limit: MoneyInput,
    /// 1 to 31. The last day of a month that lacks it.
    closing_day: i64,
    /// 1 to 31. The last day of a month that lacks it.
    due_day: i64,
}

/// Every editable value of a card.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct EditCardBody {
    /// 1 to 100 characters.
    name: String,
    /// The bank or company, 1 to 100 characters.
    issuer: String,
    /// Above zero, in the card's currency.
    limit: MoneyAmount,
    /// 1 to 31. The last day of a month that lacks it.
    closing_day: i64,
    /// 1 to 31. The last day of a month that lacks it.
    due_day: i64,
    /// The version the request saw, unless sent as `If-Match`.
    pub(super) version: Option<u64>,
}

/// The version an action on a card saw.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct CardVersionBody {
    /// The version the request saw, unless sent as `If-Match`.
    pub(super) version: Option<u64>,
}

/// The texts and days of a request, still unchecked.
struct Stated<'body> {
    texts: (&'body str, &'body str),
    days: (i64, i64),
}

fn labels(name: &str, issuer: &str) -> Result<CardLabels, Failure> {
    let name = CardName::parse(name).map_err(|_| ErrorCode::InvalidName.naming("name"))?;
    let issuer = Issuer::parse(issuer).map_err(|_| ErrorCode::InvalidName.naming("issuer"))?;
    Ok(CardLabels::new(name, issuer))
}

fn day(value: i64, field: &str) -> Result<DayOfMonth, Failure> {
    DayOfMonth::new(value).map_err(|_| ErrorCode::InvalidDay.naming(field))
}

impl Stated<'_> {
    /// What the card is, with `limit` read from the request.
    fn details<E>(&self, limit: Result<Money, E>) -> Result<CardDetails, Failure> {
        let labels = labels(self.texts.0, self.texts.1)?;
        let limit = limit.map_err(|_| ErrorCode::UnknownCurrency.naming("limit"))?;
        let limit =
            CreditLimit::new(limit).map_err(|_| ErrorCode::InvalidAmount.naming("limit"))?;
        let cycle = Cycle::new(day(self.days.0, "closingDay")?, day(self.days.1, "dueDay")?);
        Ok(CardDetails::new(labels, limit, cycle))
    }
}

impl RegisterCardBody {
    /// What the card is registered with.
    pub(super) fn details(&self) -> Result<CardDetails, Failure> {
        let stated = Stated {
            texts: (&self.name, &self.issuer),
            days: (self.closing_day, self.due_day),
        };
        stated.details(Money::try_from(&self.limit))
    }
}

impl EditCardBody {
    /// The new values.
    pub(super) fn details(&self) -> Result<CardDetails, Failure> {
        let stated = Stated {
            texts: (&self.name, &self.issuer),
            days: (self.closing_day, self.due_day),
        };
        stated.details(Money::try_from(&self.limit))
    }
}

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

/// Which page of cards.
#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub(super) struct ListCards {
    /// How many, from 1 to 100. 50 when absent.
    limit: Option<u32>,
    /// The `next` of the page before.
    cursor: Option<String>,
}

/// The id in `text`, which must be a UUID v7.
pub(super) fn card_id(text: &str) -> Option<CreditCardId> {
    let parsed = Uuid::parse_str(text).ok();
    parsed
        .filter(|uuid| uuid.get_version_num() == 7)
        .map(CreditCardId::from)
}

impl ListCards {
    /// What the use case is asked for.
    pub(super) fn query(&self) -> Result<PageQuery, Failure> {
        let size = self
            .limit
            .map_or_else(|| Some(PageSize::default()), PageSize::new);
        let size = size.ok_or_else(|| ErrorCode::InvalidRequest.naming("limit"))?;
        let unreadable = || ErrorCode::InvalidRequest.naming("cursor");
        let cursor = self.cursor.as_deref();
        let cursor = cursor.map(|text| card_id(text).ok_or_else(unreadable));
        Ok(PageQuery::new(size).after(cursor.transpose()?))
    }
}

/// A card as the answer to a request for it, with its `ETag`.
pub(super) fn answer(found: &CardProfile) -> impl IntoResponse + use<> {
    let headers = AppendHeaders([(header::ETAG, etag(found.version()))]);
    (headers, Json(CardResource::from(found)))
}
