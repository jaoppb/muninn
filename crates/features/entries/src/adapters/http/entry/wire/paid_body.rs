//! What paid an expense, as answered.

use muninn_core::money::InstallmentCount;
use muninn_shared::http::{ErrorCode, Failure, RefundBalanceResource};
use serde::Serialize;
use utoipa::ToSchema;

use super::super::super::statement_ref::StatementRef;
use super::method::PaymentMethodBody;
use super::{CardFacts, method_of};
use crate::domain::{CardId, Description, ExpenseKind, PaidFrom, Posting, RefundBalance};

/// How many installments a purchase was made in.
#[derive(Serialize, ToSchema)]
pub(super) struct InstallmentsBody {
    count: u16,
    /// The installments that stayed after the rest were cancelled, `null` without that. The
    /// value is then what they add up to.
    #[serde(rename = "cancelledAfter")]
    #[schema(required = true)]
    cancelled_after: Option<u16>,
}

/// What paid an expense.
#[derive(Serialize, ToSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(super) enum PaidFromBody {
    Account {
        #[serde(rename = "accountId")]
        account_id: String,
        /// `null` for an expense recorded before methods.
        #[schema(required = true)]
        method: Option<PaymentMethodBody>,
    },
    CreditCard {
        #[serde(rename = "cardId")]
        card_id: String,
        installments: InstallmentsBody,
        statement: StatementRef,
        refunds: RefundBalanceResource,
    },
}

/// The refunds of a card purchase, as answered.
fn refunds_of(balance: RefundBalance) -> RefundBalanceResource {
    RefundBalanceResource::new(balance.refunded().into(), balance.refundable().into())
}

fn on_card(card: CardId, posting: &Posting, facts: CardFacts) -> Result<PaidFromBody, Failure> {
    let unread = || Failure::from(ErrorCode::InternalError);
    let plan = posting.plan();
    Ok(PaidFromBody::CreditCard {
        card_id: card.to_string(),
        installments: InstallmentsBody {
            count: plan.count().get(),
            cancelled_after: plan.cancelled_after().map(InstallmentCount::get),
        },
        statement: facts.statement.ok_or_else(unread)?.into(),
        refunds: refunds_of(facts.balance.ok_or_else(unread)?),
    })
}

impl PaidFromBody {
    /// What paid `posting`, described by `description`, with the `facts` a card purchase has.
    pub(super) fn new(
        posting: &Posting,
        description: &Description<ExpenseKind>,
        facts: CardFacts,
    ) -> Result<Self, Failure> {
        match posting.paid_from() {
            PaidFrom::Account(account) => Ok(Self::Account {
                account_id: account.to_string(),
                method: method_of(description),
            }),
            PaidFrom::CreditCard(card) => on_card(card, posting, facts),
        }
    }
}
