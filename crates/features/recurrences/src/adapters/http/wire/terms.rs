//! The JSON of what each date of a recurrence registers.

use muninn_core::money::Money;
use muninn_core::text::Note;
use muninn_shared::http::{ErrorCode, Failure, MoneyInput};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::super::extract::uuid;
use crate::domain::{Amount, Method, Payment, Spending, TagId, TagSet, Terms};

/// How an account pays or receives.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, ToSchema)]
#[serde(tag = "type", rename_all = "snake_case", from = "SentMethod")]
pub(super) enum RecurringMethod {
    Pix,
    Boleto,
    /// Expenses only.
    Debit,
    Cash,
    Ted,
    /// Incomes only.
    Payroll,
}

/// Which method, as sent.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum SentKind {
    Pix,
    Boleto,
    Debit,
    Cash,
    Ted,
    Payroll,
}

/// A method read flat, so that a stray field is refused.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SentMethod {
    #[serde(rename = "type")]
    kind: SentKind,
}

impl From<SentMethod> for RecurringMethod {
    fn from(sent: SentMethod) -> Self {
        match sent.kind {
            SentKind::Pix => Self::Pix,
            SentKind::Boleto => Self::Boleto,
            SentKind::Debit => Self::Debit,
            SentKind::Cash => Self::Cash,
            SentKind::Ted => Self::Ted,
            SentKind::Payroll => Self::Payroll,
        }
    }
}

/// What pays an expense.
#[derive(Deserialize, Serialize, ToSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum RecurringPaidFrom {
    /// A bank account.
    Account {
        #[serde(rename = "accountId")]
        account_id: String,
        method: RecurringMethod,
    },
    /// A credit card, always in one installment.
    CreditCard {
        #[serde(rename = "cardId")]
        card_id: String,
    },
}

/// The entry each date registers.
#[derive(Deserialize, ToSchema)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum TermsInput {
    Expense {
        #[schema(inline)]
        value: MoneyInput,
        #[serde(rename = "placeId")]
        place_id: String,
        #[serde(rename = "paidFrom")]
        paid_from: RecurringPaidFrom,
        /// Up to 500 characters; absent for none.
        note: Option<String>,
        /// Up to 20 tags; absent for none.
        #[serde(rename = "tagIds")]
        tag_ids: Option<Vec<String>>,
    },
    Income {
        #[schema(inline)]
        value: MoneyInput,
        /// The bank account that receives it.
        #[serde(rename = "accountId")]
        account_id: String,
        #[serde(rename = "sourceId")]
        source_id: String,
        /// How it is received, when said.
        method: Option<RecurringMethod>,
        note: Option<String>,
        #[serde(rename = "tagIds")]
        tag_ids: Option<Vec<String>>,
    },
}

/// The id in `text`, or the refusal of `field`.
fn id_of<Id: From<muninn_core::Uuid>>(text: &str, field: &str) -> Result<Id, Failure> {
    let found = uuid(text).map(Id::from);
    found.ok_or_else(|| ErrorCode::InvalidRequest.naming(&format!("terms.{field}")))
}

/// The value sent, refusing an unknown currency and one not above zero.
fn amount_of(value: &MoneyInput) -> Result<Amount, Failure> {
    let field = "terms.value";
    let money = Money::try_from(value);
    let money = money.map_err(|_| ErrorCode::UnknownCurrency.naming(field))?;
    Amount::new(money).map_err(|_| ErrorCode::InvalidAmount.naming(field))
}

/// `terms` with the note and the tags sent.
fn annotated(
    terms: Terms,
    note: Option<&str>,
    tag_ids: Option<&[String]>,
) -> Result<Terms, Failure> {
    let note = note.map(Note::parse).transpose();
    let note = note.map_err(|_| ErrorCode::InvalidNote.naming("terms.note"))?;
    let sent = tag_ids.iter().copied().flatten();
    let tags = sent.map(|text| id_of::<TagId>(text, "tagIds"));
    let tags = TagSet::new(tags.collect::<Result<Vec<_>, _>>()?);
    let tags = tags.map_err(|_| ErrorCode::TooManyTags.naming("terms.tagIds"))?;
    Ok(terms.noted(note.flatten()).tagged(tags))
}

impl RecurringPaidFrom {
    fn spending(&self) -> Result<Spending, Failure> {
        Ok(match self {
            Self::Account { account_id, method } => Spending::Account {
                account: id_of(account_id, "accountId")?,
                method: (*method).into(),
            },
            Self::CreditCard { card_id } => Spending::Card(id_of(card_id, "cardId")?),
        })
    }
}

impl TermsInput {
    const fn value(&self) -> &MoneyInput {
        let (Self::Expense { value, .. } | Self::Income { value, .. }) = self;
        value
    }

    /// Who is on the other side, and how it is paid.
    fn payment(&self) -> Result<Payment, Failure> {
        Ok(match self {
            Self::Expense {
                place_id,
                paid_from,
                ..
            } => Payment::Spent {
                place: id_of(place_id, "placeId")?,
                spending: paid_from.spending()?,
            },
            Self::Income {
                account_id,
                source_id,
                method,
                ..
            } => Payment::Received {
                source: id_of(source_id, "sourceId")?,
                into: id_of(account_id, "accountId")?,
                method: method.map(Method::from),
            },
        })
    }

    pub(super) fn terms(&self) -> Result<Terms, Failure> {
        let (value, payment) = (amount_of(self.value())?, self.payment()?);
        let payment = payment.accepted();
        let payment = payment.map_err(|_| ErrorCode::MethodNotAccepted.naming("terms.method"))?;
        let (Self::Expense { note, tag_ids, .. } | Self::Income { note, tag_ids, .. }) = self;
        annotated(
            Terms::new(value, payment),
            note.as_deref(),
            tag_ids.as_deref(),
        )
    }
}

impl From<RecurringMethod> for Method {
    fn from(body: RecurringMethod) -> Self {
        match body {
            RecurringMethod::Pix => Self::Pix,
            RecurringMethod::Boleto => Self::Boleto,
            RecurringMethod::Debit => Self::Debit,
            RecurringMethod::Cash => Self::Cash,
            RecurringMethod::Ted => Self::Ted,
            RecurringMethod::Payroll => Self::Payroll,
        }
    }
}
