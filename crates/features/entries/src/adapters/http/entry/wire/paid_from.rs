//! What paid an expense: the variant that holds what only an account or only a card has.

use muninn_core::money::{InstallmentCount, InstallmentPlan};
use muninn_shared::http::{ErrorCode, Failure};
use serde::Deserialize;
use utoipa::ToSchema;

use super::method::PaymentMethodInput;
use super::{Unknown, id_of};
use crate::domain::{AccountId, CardId, Description, ExpenseKind, PaidFrom, Posting};

/// How many consecutive statements a purchase is split over, as sent.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct InstallmentsInput {
    /// 1 to 24.
    #[schema(minimum = 1, maximum = 24)]
    count: u16,
}

/// What paid an expense, as sent.
#[derive(Deserialize, ToSchema)]
#[serde(tag = "type", rename_all = "snake_case", from = "SentSource")]
pub(super) enum PaidFromInput {
    /// A bank account, whose balance the expense lowers.
    Account {
        #[serde(rename = "accountId")]
        account_id: String,
        /// How the account paid.
        method: PaymentMethodInput,
    },
    /// A credit card, whose limit the expense uses. No balance changes.
    CreditCard {
        #[serde(rename = "cardId")]
        card_id: String,
        /// 1 installment when absent.
        #[schema(value_type = InstallmentsInput, required = false)]
        installments: Option<InstallmentsInput>,
    },
    /// What was sent cannot be read as either.
    #[serde(skip)]
    Refused(Failure),
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum SentType {
    Account,
    CreditCard,
}

/// The fields only an account has.
#[derive(Deserialize)]
struct SentAccount {
    #[serde(rename = "accountId")]
    account_id: Option<String>,
    method: Option<PaymentMethodInput>,
}

/// The fields only a card has.
#[derive(Deserialize)]
struct SentCard {
    #[serde(rename = "cardId")]
    card_id: Option<String>,
    installments: Option<InstallmentsInput>,
}

/// Every field of either, read flat so that one of the other is refused by its name.
#[derive(Deserialize)]
pub(super) struct SentSource {
    #[serde(rename = "type")]
    kind: SentType,
    #[serde(flatten)]
    account: SentAccount,
    #[serde(flatten)]
    card: SentCard,
    #[serde(flatten)]
    unknown: Unknown,
}

fn missing(field: &str) -> PaidFromInput {
    PaidFromInput::Refused(ErrorCode::InvalidRequest.naming(field))
}

fn misplaced(field: &str) -> PaidFromInput {
    PaidFromInput::Refused(ErrorCode::FieldNotAccepted.naming(field))
}

impl SentCard {
    /// The path of a field of a card sent for an account.
    const fn stray(&self) -> Option<&'static str> {
        match (&self.card_id, &self.installments) {
            (Some(_), _) => Some("paidFrom.cardId"),
            (None, Some(_)) => Some("paidFrom.installments"),
            (None, None) => None,
        }
    }

    fn read(self) -> PaidFromInput {
        let installments = self.installments;
        let paid = |card_id| PaidFromInput::CreditCard {
            card_id,
            installments,
        };
        self.card_id
            .map_or_else(|| missing("paidFrom.cardId"), paid)
    }
}

impl SentAccount {
    /// The path of a field of an account sent for a card.
    const fn stray(&self) -> Option<&'static str> {
        match (&self.account_id, &self.method) {
            (Some(_), _) => Some("paidFrom.accountId"),
            (None, Some(_)) => Some("paidFrom.method"),
            (None, None) => None,
        }
    }

    fn read(self) -> PaidFromInput {
        match (self.account_id, self.method) {
            (Some(account_id), Some(method)) => PaidFromInput::Account { account_id, method },
            (None, _) => missing("paidFrom.accountId"),
            (Some(_), None) => missing("paidFrom.method"),
        }
    }
}

/// The variant `kind` states, unless a field of the other was sent too.
fn read(kind: SentType, account: SentAccount, card: SentCard) -> PaidFromInput {
    match kind {
        SentType::Account => card.stray().map_or_else(|| account.read(), misplaced),
        SentType::CreditCard => account.stray().map_or_else(|| card.read(), misplaced),
    }
}

impl From<SentSource> for PaidFromInput {
    fn from(sent: SentSource) -> Self {
        let known = sent.unknown.refuse_in("paidFrom");
        known.map_or_else(Self::Refused, |()| read(sent.kind, sent.account, sent.card))
    }
}

fn account_of(text: &str) -> Result<PaidFrom, Failure> {
    id_of::<AccountId>(text, "paidFrom.accountId").map(Into::into)
}

fn card_of(text: &str) -> Result<PaidFrom, Failure> {
    id_of::<CardId>(text, "paidFrom.cardId").map(Into::into)
}

impl PaidFromInput {
    fn source(&self) -> Result<PaidFrom, Failure> {
        match self {
            Self::Account { account_id, .. } => account_of(account_id),
            Self::CreditCard { card_id, .. } => card_of(card_id),
            Self::Refused(failure) => Err(failure.clone()),
        }
    }

    fn plan(&self) -> Result<InstallmentPlan, Failure> {
        let sent = match self {
            Self::CreditCard { installments, .. } => installments.as_ref(),
            Self::Account { .. } | Self::Refused(_) => None,
        };
        let installments = sent.map_or(InstallmentCount::ONE.get(), |sent| sent.count);
        let refused = || ErrorCode::InvalidRequest.naming("paidFrom.installments.count");
        let count = InstallmentCount::new(installments).ok_or_else(refused)?;
        Ok(InstallmentPlan::over(count))
    }

    /// The posting, with what paid it and in how many installments.
    pub(super) fn placed(
        &self,
        amount: crate::domain::Amount,
        date: muninn_core::calendar::CalendarDate,
    ) -> Result<Posting, Failure> {
        let posting = Posting::new(amount, date, self.source()?);
        Ok(posting.in_installments(self.plan()?))
    }

    /// `description` paid the way the account says, unchanged for a card.
    pub(super) fn paying(
        &self,
        description: Description<ExpenseKind>,
    ) -> Result<Description<ExpenseKind>, Failure> {
        match self {
            Self::Account { method, .. } => method.paying(description, "paidFrom.method"),
            Self::CreditCard { .. } | Self::Refused(_) => Ok(description),
        }
    }
}
