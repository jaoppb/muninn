//! What moves money on an expense, which an account or a card paid.

use muninn_core::calendar::CalendarDate;
use muninn_shared::http::{Failure, MoneyAmount, MoneyInput};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{amount_of, day_of, id_of};
use crate::domain::{AccountId, CardId, EntryProfile, ExpenseKind, PaidFrom, Posting};

/// What paid an expense, as sent.
#[derive(Deserialize, ToSchema)]
#[serde(tag = "type", rename_all = "snake_case", try_from = "SentSource")]
pub(super) enum PaidFromInput {
    /// A bank account, whose balance the expense lowers.
    Account {
        #[serde(rename = "accountId")]
        account_id: String,
    },
    /// A credit card, whose limit the expense uses. No balance changes.
    CreditCard {
        #[serde(rename = "cardId")]
        card_id: String,
    },
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum SentType {
    Account,
    CreditCard,
}

/// The fields of what paid, read flat so that a stray one is refused.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SentSource {
    #[serde(rename = "type")]
    kind: SentType,
    #[serde(rename = "accountId")]
    account_id: Option<String>,
    #[serde(rename = "cardId")]
    card_id: Option<String>,
}

impl TryFrom<SentSource> for PaidFromInput {
    type Error = &'static str;

    fn try_from(sent: SentSource) -> Result<Self, Self::Error> {
        match (sent.kind, sent.account_id, sent.card_id) {
            (SentType::Account, Some(account_id), None) => Ok(Self::Account { account_id }),
            (SentType::CreditCard, None, Some(card_id)) => Ok(Self::CreditCard { card_id }),
            _ => Err("name the account or the card that paid, and only that"),
        }
    }
}

/// What moves money on an expense, as sent.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct ChargeInput {
    /// Above zero, in the currency of the account or card.
    value: MoneyInput,
    /// `YYYY-MM-DD`.
    date: String,
    /// The bank account or credit card that paid.
    paid_from: PaidFromInput,
}

impl PaidFromInput {
    fn source(&self) -> Result<PaidFrom, Failure> {
        Ok(match self {
            Self::Account { account_id } => id_of::<AccountId>(account_id, "accountId")?.into(),
            Self::CreditCard { card_id } => id_of::<CardId>(card_id, "cardId")?.into(),
        })
    }
}

impl ChargeInput {
    pub(super) fn posting(&self) -> Result<Posting, Failure> {
        let (amount, date) = (amount_of(&self.value)?, day_of(&self.date)?);
        Ok(Posting::new(amount, date, self.paid_from.source()?))
    }
}

/// What paid an expense.
#[derive(Serialize, ToSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(super) enum PaidFromBody {
    Account {
        #[serde(rename = "accountId")]
        account_id: String,
    },
    CreditCard {
        #[serde(rename = "cardId")]
        card_id: String,
    },
}

impl From<PaidFrom> for PaidFromBody {
    fn from(source: PaidFrom) -> Self {
        match source {
            PaidFrom::Account(account) => Self::Account {
                account_id: account.to_string(),
            },
            PaidFrom::CreditCard(card) => Self::CreditCard {
                card_id: card.to_string(),
            },
        }
    }
}

/// What paid and the statement it is on.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct Charged {
    paid_from: PaidFromBody,
    /// The closing date of the card statement it is on, `null` for one paid from an account.
    #[schema(required = true)]
    statement_closing_date: Option<String>,
}

/// What moves money on an expense.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct ChargeFields {
    #[serde(rename = "id")]
    entry_id: String,
    value: MoneyAmount,
    /// `YYYY-MM-DD`.
    date: String,
    #[serde(flatten)]
    charged: Charged,
}

impl ChargeFields {
    pub(super) fn new(found: &EntryProfile<ExpenseKind>, closing: Option<CalendarDate>) -> Self {
        let posting = found.entry().details().posting();
        Self {
            entry_id: found.key().entry_id().to_string(),
            value: posting.amount().money().into(),
            date: posting.date().to_string(),
            charged: Charged {
                paid_from: posting.paid_from().into(),
                statement_closing_date: closing.map(|date| date.to_string()),
            },
        }
    }
}
