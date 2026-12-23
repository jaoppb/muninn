//! The JSON of a payment method.

use muninn_core::calendar::CalendarDate;
use muninn_shared::http::{ErrorCode, Failure};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::domain::{Description, EntryKind, PaymentMethod};

/// How an entry was paid, as sent. Only a boleto may hold a due date.
#[derive(Deserialize, ToSchema)]
#[serde(tag = "type", rename_all = "snake_case", try_from = "SentMethod")]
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

impl TryFrom<SentMethod> for PaymentMethodInput {
    type Error = &'static str;

    fn try_from(sent: SentMethod) -> Result<Self, Self::Error> {
        let stray = sent.due_date.is_some() && !matches!(sent.kind, SentKind::Boleto);
        let due_date = sent.due_date;
        let method = match sent.kind {
            SentKind::Pix => Self::Pix,
            SentKind::Boleto => Self::Boleto { due_date },
            SentKind::Debit => Self::Debit,
            SentKind::Cash => Self::Cash,
            SentKind::Ted => Self::Ted,
        };
        (!stray)
            .then_some(method)
            .ok_or("only a boleto has a due date")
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
}

/// The due date in `text`, or the refusal of `dueDate`.
fn date_of(text: Option<&str>) -> Result<Option<CalendarDate>, Failure> {
    let parsed = text.map(str::parse).transpose();
    parsed.map_err(|_| ErrorCode::InvalidRequest.naming("dueDate"))
}

impl PaymentMethodInput {
    fn method(&self) -> Result<PaymentMethod, Failure> {
        Ok(match self {
            Self::Pix => PaymentMethod::Pix,
            Self::Boleto { due_date } => PaymentMethod::Boleto(date_of(due_date.as_deref())?),
            Self::Debit => PaymentMethod::Debit,
            Self::Cash => PaymentMethod::Cash,
            Self::Ted => PaymentMethod::Ted,
        })
    }

    /// `description` paid this way.
    pub(super) fn paying<K: EntryKind>(
        &self,
        description: Description<K>,
    ) -> Result<Description<K>, Failure> {
        let paid = description.paid_with(Some(self.method()?));
        paid.map_err(|_| ErrorCode::MethodNotAccepted.naming("method"))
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
        }
    }
}
