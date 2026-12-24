//! The JSON and the query of requests.

use muninn_core::Uuid;
use muninn_core::money::Money;
use muninn_shared::http::{
    ColorKey, ErrorCode, Failure, IconKey, InstallmentRefundKey, MoneyAmount, MoneyInput, color,
    icon,
};
use serde::Deserialize;
use serde_json::{Map, Value};
use utoipa::{IntoParams, ToSchema};

use crate::application::{PageQuery, PageSize};
use crate::domain::{
    BankId, CardBank, CardDetails, CardLabels, CardName, CreditCardId, CreditLimit, Cycle,
    DayOfMonth, LastFour, ProductKey, Registration,
};

/// What a card is called and where it is from, as sent.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct LabelsInput {
    /// 1 to 100 characters, not holding a card number.
    name: String,
    /// One of the person's banks.
    bank_id: String,
    /// The key of a card product of that bank.
    product: Option<String>,
    /// The last 4 digits of the card's number. The number itself is never taken.
    last_four: Option<String>,
}

/// The fields a body holds that the API does not know. `deny_unknown_fields` does not work with
/// `flatten`, so they are collected and refused.
#[derive(Default, Deserialize)]
pub(super) struct Unknown(Map<String, Value>);

/// Which card a registration makes, and how it looks.
#[derive(Deserialize, ToSchema)]
pub(super) struct RegisterHead {
    /// A UUID v7 the client chose.
    #[serde(rename = "id")]
    pub(super) card_id: String,
    /// What to draw the card with. Without it, the default.
    #[schema(value_type = Option<IconKey>)]
    icon: Option<String>,
    /// What to tint the card with. Without it, none.
    #[schema(value_type = Option<ColorKey>)]
    color: Option<String>,
    /// What refunds of installment purchases do by default. Without it, `credit`.
    #[serde(rename = "installmentRefund")]
    installment_refund: Option<InstallmentRefundKey>,
}

/// A new credit card.
#[derive(Deserialize, ToSchema)]
pub(super) struct RegisterCardBody {
    #[serde(flatten)]
    pub(super) head: RegisterHead,
    #[serde(flatten)]
    labels: LabelsInput,
    #[serde(flatten)]
    terms: RegisterTerms,
    #[serde(flatten)]
    #[schema(ignore)]
    unknown: Unknown,
}

// No other `flatten` nests in here: its fields would be left over in `Unknown`.
/// The limit and nominal statement days of a new card.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct RegisterTerms {
    /// Above zero.
    limit: MoneyInput,
    /// 1 to 31. The last day of a month that lacks it.
    closing_day: i64,
    /// 1 to 31. The last day of a month that lacks it.
    due_day: i64,
}

/// Every editable value of a card.
#[derive(Deserialize, ToSchema)]
pub(super) struct EditCardBody {
    #[serde(flatten)]
    labels: LabelsInput,
    #[serde(flatten)]
    terms: EditTerms,
    /// The version the request saw, unless sent as `If-Match`.
    pub(super) version: Option<u64>,
    #[serde(flatten)]
    #[schema(ignore)]
    unknown: Unknown,
}

/// The limit and days a card should have.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct EditTerms {
    /// Above zero, in the card's currency.
    limit: MoneyAmount,
    /// 1 to 31. The last day of a month that lacks it.
    closing_day: i64,
    /// 1 to 31. The last day of a month that lacks it.
    due_day: i64,
}

/// The version an action on a card saw.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct CardVersionBody {
    /// The version the request saw, unless sent as `If-Match`.
    pub(super) version: Option<u64>,
}

/// The icon to draw a card with, `null` for none. The field has to be there.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ChangeCardIconBody {
    /// The icon, or `null` to clear it.
    #[serde(deserialize_with = "Option::deserialize")]
    #[schema(required = true, value_type = Option<IconKey>)]
    pub(super) icon: Option<String>,
    /// The version the request saw, unless sent as `If-Match`.
    pub(super) version: Option<u64>,
}

/// The color to tint a card with, `null` for none. The field has to be there.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ChangeCardColorBody {
    /// The color, or `null` to clear it.
    #[serde(deserialize_with = "Option::deserialize")]
    #[schema(required = true, value_type = Option<ColorKey>)]
    pub(super) color: Option<String>,
    /// The version the request saw, unless sent as `If-Match`.
    pub(super) version: Option<u64>,
}

/// The installment refund rule a card should have.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct ChangeCardInstallmentRefundBody {
    /// The rule.
    pub(super) installment_refund: InstallmentRefundKey,
    /// The version the request saw, unless sent as `If-Match`.
    pub(super) version: Option<u64>,
}

fn day(value: i64, field: &str) -> Result<DayOfMonth, Failure> {
    DayOfMonth::new(value).map_err(|_| ErrorCode::InvalidDay.naming(field))
}

impl Unknown {
    pub(super) fn refuse(&self) -> Result<(), Failure> {
        let first = self.0.keys().next();
        first.map_or(Ok(()), |name| Err(ErrorCode::InvalidRequest.naming(name)))
    }
}

impl LabelsInput {
    fn labels(&self) -> Result<CardLabels, Failure> {
        let name = CardName::parse(&self.name);
        let name = name.map_err(|_| ErrorCode::InvalidName.naming("name"))?;
        Ok(CardLabels::new(name, self.bank()?))
    }

    fn bank(&self) -> Result<CardBank, Failure> {
        let unknown = || ErrorCode::UnknownBank.naming("bankId");
        let bank_id = Uuid::parse_str(&self.bank_id).map_err(|_| unknown())?;
        let product = self.product.as_deref().map(ProductKey::parse);
        let product = product.transpose();
        let product = product.map_err(|_| ErrorCode::UnknownCardProduct.naming("product"))?;
        let digits = self.last_four.as_deref().map(LastFour::parse).transpose();
        let digits = digits.map_err(|_| ErrorCode::InvalidLastFour.naming("lastFour"))?;
        Ok(CardBank::new(BankId::from(bank_id))
            .as_product(product)
            .ending(digits))
    }
}

fn cycle(closing: i64, due: i64) -> Result<Cycle, Failure> {
    let closing = day(closing, "closingDay")?;
    Ok(Cycle::new(closing, day(due, "dueDay")?))
}

/// The limit read from the request.
fn limit<E>(sent: Result<Money, E>) -> Result<CreditLimit, Failure> {
    let money = sent.map_err(|_| ErrorCode::UnknownCurrency.naming("limit"))?;
    CreditLimit::new(money).map_err(|_| ErrorCode::InvalidAmount.naming("limit"))
}

impl RegisterCardBody {
    /// What the card is registered with.
    pub(super) fn registration(&self) -> Result<Registration, Failure> {
        self.unknown.refuse()?;
        let labels = self.labels.labels()?;
        let limit = limit(Money::try_from(&self.terms.limit))?;
        let cycle = cycle(self.terms.closing_day, self.terms.due_day)?;
        let details = CardDetails::new(labels, limit, cycle);
        let drawn = icon(self.head.icon.as_deref())?;
        let tinted = color(self.head.color.as_deref())?;
        let rule = self.head.installment_refund.map(Into::into);
        let registration = Registration::from(details).drawn(drawn).tinted(tinted);
        Ok(registration.refunding(rule.unwrap_or_default()))
    }
}

impl EditCardBody {
    /// The new values.
    pub(super) fn details(&self) -> Result<CardDetails, Failure> {
        self.unknown.refuse()?;
        let labels = self.labels.labels()?;
        let limit = limit(Money::try_from(&self.terms.limit))?;
        let cycle = cycle(self.terms.closing_day, self.terms.due_day)?;
        Ok(CardDetails::new(labels, limit, cycle))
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
