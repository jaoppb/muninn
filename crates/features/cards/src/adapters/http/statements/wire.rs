//! The JSON and the query of requests.

use muninn_core::Uuid;
use muninn_core::calendar::CalendarDate;
use muninn_core::money::Money;
use muninn_shared::http::{ErrorCode, Failure, MoneyAmount};
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

use crate::adapters::http::wire::Unknown;
use crate::application::{PageSize, StatementQuery};
use crate::domain::{Asked, Funding, PayingAccountId, PaymentId, PaymentKey, Proposal};

/// Which payment, from which account.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct PayingInput {
    /// A UUID v7 the client chose.
    #[serde(rename = "id")]
    payment_id: String,
    /// The bank account that pays.
    account_id: String,
}

/// What is paid and carried, in the card's currency.
#[derive(Deserialize, ToSchema)]
pub(super) struct PaidInput {
    /// Above zero, at most what is outstanding.
    amount: MoneyAmount,
    /// The day it is paid, `YYYY-MM-DD`, not before the closing date.
    date: String,
    /// The whole line to put on the next statement, at least the rest. It settles this one.
    carry: Option<MoneyAmount>,
}

/// A payment of a statement.
#[derive(Deserialize, ToSchema)]
pub(super) struct PayStatementBody {
    #[serde(flatten)]
    paying: PayingInput,
    #[serde(flatten)]
    paid: PaidInput,
    /// The version the request saw, unless sent as `If-Match`.
    pub(super) version: Option<u64>,
    #[serde(flatten)]
    #[schema(ignore)]
    unknown: Unknown,
}

/// Which payment to void.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct VoidPaymentBody {
    payment_id: String,
    /// The version the request saw, unless sent as `If-Match`.
    pub(super) version: Option<u64>,
}

/// The due date one statement should have.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct DueDateBody {
    /// `YYYY-MM-DD`, not before the closing date. Used as sent.
    due_date: String,
    /// The version the request saw, unless sent as `If-Match`.
    pub(super) version: Option<u64>,
}

fn unreadable(field: &str) -> Failure {
    ErrorCode::InvalidRequest.naming(field)
}

fn uuid(text: &str, field: &str) -> Result<Uuid, Failure> {
    let parsed = Uuid::parse_str(text).ok();
    let parsed = parsed.filter(|uuid| uuid.get_version_num() == 7);
    parsed.ok_or_else(|| unreadable(field))
}

fn date(text: &str, field: &str) -> Result<CalendarDate, Failure> {
    text.parse().map_err(|_| unreadable(field))
}

fn money(sent: &MoneyAmount, field: &str) -> Result<Money, Failure> {
    Money::try_from(sent).map_err(|_| ErrorCode::UnknownCurrency.naming(field))
}

impl PayStatementBody {
    /// The payment asked of the statement closing on `closing`.
    pub(super) fn proposal(&self, closing: CalendarDate) -> Result<Proposal, Failure> {
        self.unknown.refuse()?;
        let (paying, paid) = (&self.paying, &self.paid);
        let payment_id = PaymentId::from(uuid(&paying.payment_id, "id")?);
        let account = PayingAccountId::from(uuid(&paying.account_id, "accountId")?);
        let funding = Funding::new(account, date(&paid.date, "date")?);
        let carry = paid.carry.as_ref().map(|sent| money(sent, "carry"));
        let asked = Asked::new(money(&paid.amount, "amount")?, carry.transpose()?);
        let key = PaymentKey::new(payment_id, closing);
        Ok(Proposal::new(key, funding, asked))
    }
}

impl VoidPaymentBody {
    pub(super) fn payment_id(&self) -> Result<PaymentId, Failure> {
        Ok(PaymentId::from(uuid(&self.payment_id, "paymentId")?))
    }
}

impl DueDateBody {
    pub(super) fn due(&self) -> Result<CalendarDate, Failure> {
        date(&self.due_date, "dueDate")
    }
}

/// Which page of statements.
#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub(super) struct ListStatements {
    /// How many, from 1 to 100. 50 when absent.
    limit: Option<u32>,
    /// The `next` of the page before.
    cursor: Option<String>,
}

impl ListStatements {
    pub(super) fn query(&self) -> Result<StatementQuery, Failure> {
        let size = self
            .limit
            .map_or_else(|| Some(PageSize::default()), PageSize::new);
        let size = size.ok_or_else(|| unreadable("limit"))?;
        let cursor = self.cursor.as_deref();
        let cursor = cursor.map(|text| date(text, "cursor"));
        Ok(StatementQuery::new(size).after(cursor.transpose()?))
    }
}
