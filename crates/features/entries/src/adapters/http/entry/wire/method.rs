//! The JSON of a payment method.

use muninn_core::calendar::CalendarDate;
use muninn_shared::http::{ErrorCode, Failure};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::domain::{Description, EntryKind, PaymentMethod};

/// How an entry was paid, as sent. Only a boleto may hold a due date.
#[derive(Deserialize, ToSchema)]
#[serde(tag = "type", rename_all = "snake_case", from = "SentMethod")]
pub(super) enum PaymentMethodInput {
    Pix,
    Boleto {
        /// `YYYY-MM-DD`; absent for none.
        #[serde(rename = "dueDate")]
        due_date: Option<String>,
    },
    /// Expenses only.
    Debit,
    Cash,
    Ted,
    /// Incomes only.
    Payroll,
    /// What was sent holds a field of another method.
    #[serde(skip)]
    Stray,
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

/// The fields of a method, read flat so that a stray one is refused.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SentMethod {
    #[serde(rename = "type")]
    kind: SentKind,
    #[serde(rename = "dueDate")]
    due_date: Option<String>,
}

impl From<SentMethod> for PaymentMethodInput {
    fn from(sent: SentMethod) -> Self {
        let stray = sent.due_date.is_some() && !matches!(sent.kind, SentKind::Boleto);
        match sent.kind {
            _ if stray => Self::Stray,
            SentKind::Pix => Self::Pix,
            SentKind::Boleto => Self::Boleto {
                due_date: sent.due_date,
            },
            SentKind::Debit => Self::Debit,
            SentKind::Cash => Self::Cash,
            SentKind::Ted => Self::Ted,
            SentKind::Payroll => Self::Payroll,
        }
    }
}

/// How an entry was paid.
#[derive(Serialize, ToSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(super) enum PaymentMethodBody {
    Pix,
    Boleto {
        /// `YYYY-MM-DD`, `null` when not said.
        #[serde(rename = "dueDate")]
        #[schema(required = true)]
        due_date: Option<String>,
    },
    Debit,
    Cash,
    Ted,
    Payroll,
}

/// The due date in `text`, or the refusal of `field`.
fn date_of(text: Option<&str>, field: &str) -> Result<Option<CalendarDate>, Failure> {
    let parsed = text.map(str::parse).transpose();
    parsed.map_err(|_| ErrorCode::InvalidRequest.naming(field))
}

/// A boleto due on the date in `text`, refused as `field`.
fn boleto(text: Option<&str>, field: &str) -> Result<PaymentMethod, Failure> {
    date_of(text, field).map(PaymentMethod::Boleto)
}

impl PaymentMethodInput {
    /// The method, whose fields are named below `path` in a refusal.
    fn method(&self, path: &str) -> Result<PaymentMethod, Failure> {
        let due = || format!("{path}.dueDate");
        Ok(match self {
            Self::Pix => PaymentMethod::Pix,
            Self::Boleto { due_date } => return boleto(due_date.as_deref(), &due()),
            Self::Debit => PaymentMethod::Debit,
            Self::Cash => PaymentMethod::Cash,
            Self::Ted => PaymentMethod::Ted,
            Self::Payroll => PaymentMethod::Payroll,
            Self::Stray => return Err(ErrorCode::FieldNotAccepted.naming(&due())),
        })
    }

    /// `description` paid this way, sent as `path`.
    pub(super) fn paying<K: EntryKind>(
        &self,
        description: Description<K>,
        path: &str,
    ) -> Result<Description<K>, Failure> {
        let paid = description.paid_with(Some(self.method(path)?));
        paid.map_err(|_| ErrorCode::MethodNotAccepted.naming(path))
    }
}

impl From<PaymentMethod> for PaymentMethodBody {
    fn from(method: PaymentMethod) -> Self {
        match method {
            PaymentMethod::Pix => Self::Pix,
            PaymentMethod::Boleto(due_date) => Self::Boleto {
                due_date: due_date.map(|date| date.to_string()),
            },
            PaymentMethod::Debit => Self::Debit,
            PaymentMethod::Cash => Self::Cash,
            PaymentMethod::Ted => Self::Ted,
            PaymentMethod::Payroll => Self::Payroll,
        }
    }
}
