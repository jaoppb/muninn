//! What a recurrence registers, as it is answered.

use muninn_shared::http::MoneyAmount;
use serde::Serialize;
use utoipa::ToSchema;

use super::terms::{RecurringMethod, RecurringPaidFrom};
use crate::domain::{Method, Payment, Spending, Terms};

/// The entry each date registers, every field of it.
#[derive(Serialize, ToSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(super) enum ShownTerms {
    Expense {
        #[schema(inline)]
        value: MoneyAmount,
        #[serde(rename = "placeId")]
        place_id: String,
        #[serde(rename = "paidFrom")]
        paid_from: RecurringPaidFrom,
        /// `null` for none.
        #[schema(required = true)]
        note: Option<String>,
        #[serde(rename = "tagIds")]
        tag_ids: Vec<String>,
    },
    Income {
        #[schema(inline)]
        value: MoneyAmount,
        /// The bank account that receives it.
        #[serde(rename = "accountId")]
        account_id: String,
        #[serde(rename = "sourceId")]
        source_id: String,
        /// `null` when not said.
        #[schema(required = true)]
        method: Option<RecurringMethod>,
        /// `null` for none.
        #[schema(required = true)]
        note: Option<String>,
        #[serde(rename = "tagIds")]
        tag_ids: Vec<String>,
    },
}

impl From<Method> for RecurringMethod {
    fn from(method: Method) -> Self {
        match method {
            Method::Pix => Self::Pix,
            Method::Boleto => Self::Boleto,
            Method::Debit => Self::Debit,
            Method::Cash => Self::Cash,
            Method::Ted => Self::Ted,
            Method::Payroll => Self::Payroll,
        }
    }
}

impl From<&Terms> for ShownTerms {
    fn from(terms: &Terms) -> Self {
        let value = terms.value().money().into();
        let note = terms.note().map(|note| note.as_str().to_owned());
        let tag_ids = terms.tags().iter().map(|tag| tag.to_string()).collect();
        match terms.payment() {
            Payment::Spent { place, spending } => Self::Expense {
                value,
                place_id: place.to_string(),
                paid_from: spending.into(),
                note,
                tag_ids,
            },
            Payment::Received {
                source,
                into,
                method,
            } => Self::Income {
                value,
                account_id: into.to_string(),
                source_id: source.to_string(),
                method: method.map(RecurringMethod::from),
                note,
                tag_ids,
            },
        }
    }
}

impl From<Spending> for RecurringPaidFrom {
    fn from(spending: Spending) -> Self {
        match spending {
            Spending::Account { account, method } => Self::Account {
                account_id: account.to_string(),
                method: method.into(),
            },
            Spending::Card(card) => Self::CreditCard {
                card_id: card.to_string(),
            },
        }
    }
}
