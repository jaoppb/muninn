//! The JSON and the query of requests.

use muninn_core::Uuid;
use muninn_core::money::Money;
use muninn_shared::http::{
    ColorKey, ErrorCode, Failure, IconKey, InstallmentRefundKey, LookInput, MoneyAmount, MoneyInput,
};
use serde::Deserialize;
use serde_json::{Map, Value};
use utoipa::{IntoParams, ToSchema};

use crate::application::{PageQuery, PageSize};
use crate::domain::{
    BankId, CardBank, CardDetails, CardLabels, CardName, CreditCardId, CreditLimit, Cycle,
    DayOfMonth, LastFour, ProductKey, Registration,
};

/// Where a card is from, as sent.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct IssuerInput {
    /// One of the person's banks.
    bank_id: String,
    /// The key of a card product of that bank.
    product: Option<String>,
    /// The last 4 digits of the card's number. The number itself is never taken.
    last_four: Option<String>,
}

/// What a card is called and where it is from, as sent.
#[derive(Deserialize, ToSchema)]
pub(super) struct LabelsInput {
    /// 1 to 100 characters, not holding a card number.
    name: String,
    issuer: IssuerInput,
}

/// The nominal statement days, as sent.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct CycleInput {
    /// 1 to 31. The last day of a month that lacks it.
    closing_day: i64,
    /// 1 to 31. The last day of a month that lacks it.
    due_day: i64,
}

/// The fields a body holds that the API does not know, collected to be refused.
#[derive(Default, Deserialize)]
pub(super) struct Unknown(Map<String, Value>);

/// Which card a registration makes, and how it looks.
#[derive(Deserialize, ToSchema)]
pub(super) struct RegisterHead {
    /// A UUID v7 the client chose.
    #[serde(rename = "id")]
    pub(super) card_id: String,
    /// What to draw the card with. Without it, the default and no color.
    look: Option<LookInput>,
    /// What refunds of installment purchases do by default. Without it, `credit`.
    #[serde(rename = "installmentRefund")]
    installment_refund: Option<InstallmentRefundKey>,
}

// No `flatten` nests below: its fields would be left over in `Unknown`.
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

/// The limit and nominal statement days of a new card.
#[derive(Deserialize, ToSchema)]
pub(super) struct RegisterTerms {
    /// Above zero.
    limit: MoneyInput,
    cycle: CycleInput,
}

/// Every editable value of a card.
#[derive(Deserialize, ToSchema)]
pub(super) struct EditCardBody {
    #[serde(flatten)]
    labels: LabelsInput,
    #[serde(flatten)]
    terms: EditTerms,
    #[serde(flatten)]
    #[schema(ignore)]
    unknown: Unknown,
}

/// The limit and days a card should have.
#[derive(Deserialize, ToSchema)]
pub(super) struct EditTerms {
    /// Above zero, in the card's currency.
    limit: MoneyAmount,
    cycle: CycleInput,
}

/// The icon to draw a card with, `null` for none. The field has to be there.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ChangeCardIconBody {
    /// The icon, or `null` to clear it.
    #[serde(deserialize_with = "Option::deserialize")]
    #[schema(required = true, value_type = Option<IconKey>)]
    pub(super) icon: Option<String>,
}

/// The color to tint a card with, `null` for none. The field has to be there.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ChangeCardColorBody {
    /// The color, or `null` to clear it.
    #[serde(deserialize_with = "Option::deserialize")]
    #[schema(required = true, value_type = Option<ColorKey>)]
    pub(super) color: Option<String>,
}

/// The installment refund rule a card should have.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct ChangeCardInstallmentRefundBody {
    /// The rule.
    pub(super) installment_refund: InstallmentRefundKey,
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
        let unknown = || ErrorCode::UnknownBank.naming("issuer.bankId");
        let bank_id = Uuid::parse_str(&self.issuer.bank_id).map_err(|_| unknown())?;
        let product = self.issuer.product.as_deref().map(ProductKey::parse);
        let product = product.transpose();
        let refused = |_| ErrorCode::UnknownCardProduct.naming("issuer.product");
        let product = product.map_err(refused)?;
        let digits = self.issuer.last_four.as_deref().map(LastFour::parse);
        let refused = |_| ErrorCode::InvalidLastFour.naming("issuer.lastFour");
        let digits = digits.transpose().map_err(refused)?;
        Ok(CardBank::new(BankId::from(bank_id))
            .as_product(product)
            .ending(digits))
    }
}

fn cycle(sent: &CycleInput) -> Result<Cycle, Failure> {
    let closing = day(sent.closing_day, "cycle.closingDay")?;
    Ok(Cycle::new(closing, day(sent.due_day, "cycle.dueDay")?))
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
        let cycle = cycle(&self.terms.cycle)?;
        let details = CardDetails::new(labels, limit, cycle);
        let asked = self.head.look.as_ref();
        let drawn = asked.map(LookInput::icon).transpose()?.flatten();
        let tinted = asked.map(LookInput::color).transpose()?.flatten();
        let rule = self.head.installment_refund.map(Into::into);
        let drawn = Registration::from(details).drawn(drawn).tinted(tinted);
        Ok(drawn.refunding(rule.unwrap_or_default()))
    }
}

impl EditCardBody {
    /// The new values.
    pub(super) fn details(&self) -> Result<CardDetails, Failure> {
        self.unknown.refuse()?;
        let labels = self.labels.labels()?;
        let limit = limit(Money::try_from(&self.terms.limit))?;
        let cycle = cycle(&self.terms.cycle)?;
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
