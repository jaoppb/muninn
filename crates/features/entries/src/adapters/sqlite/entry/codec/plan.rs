//! What moves money since version 4 of an expense: a card purchase has installments.

use muninn_core::Uuid;
use muninn_core::event_store::Cause;
use muninn_core::money::{InstallmentCount, InstallmentPlan, Money};
use serde::{Deserialize, Serialize};

use super::{MoneyV1, PaidFromV3, PostingV3, amount};
use crate::domain::{AccountId, CardId, PaidFrom, Posting};

/// What a cancellation left: the first `after` installments of what was `total`.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CancelledV4 {
    after: u16,
    total: MoneyV1,
}

/// What paid, as stored.
#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
enum PaidFromV4 {
    Account {
        account_id: String,
    },
    CreditCard {
        card_id: String,
        installments: u16,
        #[serde(skip_serializing_if = "Option::is_none")]
        cancelled: Option<CancelledV4>,
    },
}

/// What moves money.
#[derive(Serialize, Deserialize)]
pub(super) struct PostingV4 {
    value: MoneyV1,
    date: String,
    paid_from: PaidFromV4,
}

impl From<PostingV3> for PostingV4 {
    fn from(old: PostingV3) -> Self {
        let paid_from = match old.paid_from {
            PaidFromV3::Account { account_id } => PaidFromV4::Account { account_id },
            PaidFromV3::CreditCard { card_id } => PaidFromV4::CreditCard {
                card_id,
                installments: InstallmentCount::ONE.get(),
                cancelled: None,
            },
        };
        Self {
            value: old.value,
            date: old.date,
            paid_from,
        }
    }
}

fn card(card: CardId, posting: &Posting) -> PaidFromV4 {
    let plan = posting.plan();
    let cancelled = plan.cancelled_after().map(|kept| CancelledV4 {
        after: kept.get(),
        total: plan.total(posting.amount().money()).into(),
    });
    PaidFromV4::CreditCard {
        card_id: card.to_string(),
        installments: plan.count().get(),
        cancelled,
    }
}

impl From<&Posting> for PostingV4 {
    fn from(posting: &Posting) -> Self {
        let paid_from = match posting.paid_from() {
            PaidFrom::Account(account) => PaidFromV4::Account {
                account_id: account.to_string(),
            },
            PaidFrom::CreditCard(found) => card(found, posting),
        };
        Self {
            value: posting.amount().money().into(),
            date: posting.date().to_string(),
            paid_from,
        }
    }
}

fn count(value: u16) -> Result<InstallmentCount, Cause> {
    InstallmentCount::new(value).ok_or_else(|| "installments are from 1 to 24".into())
}

fn plan(installments: u16, cancelled: Option<CancelledV4>) -> Result<InstallmentPlan, Cause> {
    let installments = count(installments)?;
    let Some(cancelled) = cancelled else {
        return Ok(InstallmentPlan::over(installments));
    };
    let total = &cancelled.total;
    let total = Money::new(total.minor_units, total.currency.parse()?);
    let plan = InstallmentPlan::cancelled(installments, count(cancelled.after)?, total);
    plan.ok_or_else(|| "a cancellation leaves fewer installments".into())
}

/// What paid and in how many installments.
struct Paid {
    source: PaidFrom,
    plan: InstallmentPlan,
}

fn on_account(account_id: &str) -> Result<Paid, Cause> {
    let account = AccountId::from(Uuid::parse_str(account_id)?);
    Ok(Paid {
        source: account.into(),
        plan: InstallmentPlan::default(),
    })
}

fn on_card(
    card_id: &str,
    installments: u16,
    cancelled: Option<CancelledV4>,
) -> Result<Paid, Cause> {
    let card = CardId::from(Uuid::parse_str(card_id)?);
    let plan = plan(installments, cancelled)?;
    Ok(Paid {
        source: card.into(),
        plan,
    })
}

fn paid(record: PaidFromV4) -> Result<Paid, Cause> {
    match record {
        PaidFromV4::Account { account_id } => on_account(&account_id),
        PaidFromV4::CreditCard {
            card_id,
            installments,
            cancelled,
        } => on_card(&card_id, installments, cancelled),
    }
}

impl TryFrom<PostingV4> for Posting {
    type Error = Cause;

    fn try_from(record: PostingV4) -> Result<Self, Cause> {
        let Paid { source, plan } = paid(record.paid_from)?;
        let posting = Self::new(amount(&record.value)?, record.date.parse()?, source);
        Ok(posting.in_installments(plan))
    }
}
