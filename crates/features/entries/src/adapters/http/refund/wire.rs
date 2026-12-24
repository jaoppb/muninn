//! The JSON of requests and responses about refunds.

use std::borrow::Borrow;

use muninn_core::calendar::CalendarDate;
use muninn_core::money::Money;
use muninn_shared::http::{ErrorCode, Failure, InstallmentRefundKey, MoneyAmount, MoneyInput};
use serde::{Deserialize, Serialize, Serializer};
use utoipa::ToSchema;

use super::super::wire::item_id;
use crate::application::{CardStatement, RefundDraft, RefundProfile, RefundValues};
use crate::domain::{Amount, EntryState, Note, RefundId};

/// The values of a refund, as sent.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct ValuesInput {
    /// Above zero, in the currency of the purchase.
    value: MoneyInput,
    /// `YYYY-MM-DD`, on or after the purchase.
    date: String,
    /// What it does to installments that are not on closed statements. Without it, a new refund
    /// takes the card's and an amended one keeps its own.
    installment_refund: Option<InstallmentRefundKey>,
    /// Up to 500 characters; absent for none.
    note: Option<String>,
}

/// A new refund of a card purchase.
#[derive(Deserialize, ToSchema)]
pub(super) struct RegisterRefundBody {
    /// A UUID v7 the client chose.
    #[serde(rename = "id")]
    refund_id: String,
    /// The card purchase it refunds.
    #[serde(rename = "expenseId")]
    expense_id: String,
    #[serde(flatten)]
    values: ValuesInput,
}

/// The new values of a refund. They replace all the old ones.
#[derive(Deserialize, ToSchema)]
pub(super) struct AmendRefundBody {
    #[serde(flatten)]
    pub(super) values: ValuesInput,
    /// The version the request saw, unless sent as `If-Match`.
    pub(super) version: Option<u64>,
}

/// The version an action on a refund saw.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct RefundVersionBody {
    /// The version the request saw, unless sent as `If-Match`.
    pub(super) version: Option<u64>,
}

impl ValuesInput {
    pub(super) fn values(&self) -> Result<RefundValues, Failure> {
        let money = Money::try_from(&self.value);
        let money = money.map_err(|_| ErrorCode::UnknownCurrency.naming("value"))?;
        let amount = Amount::new(money).map_err(|_| ErrorCode::InvalidAmount.naming("value"))?;
        let date: CalendarDate = self
            .date
            .parse()
            .map_err(|_| ErrorCode::InvalidRequest.naming("date"))?;
        let note = self.note.as_deref().map(Note::parse).transpose();
        let note = note.map_err(|_| ErrorCode::InvalidNote.naming("note"))?;
        let rule = self.installment_refund.map(Into::into);
        Ok(RefundValues::new(amount, date)
            .ruled(rule)
            .noted(note.flatten()))
    }
}

/// The refund a registration creates.
pub(super) struct Asked {
    refund_id: RefundId,
    draft: RefundDraft,
}

impl Asked {
    pub(super) const fn refund_id(&self) -> RefundId {
        self.refund_id
    }

    pub(super) fn draft(self) -> RefundDraft {
        self.draft
    }
}

impl RegisterRefundBody {
    /// The refund's id and what it refunds.
    pub(super) fn asked(&self) -> Result<Asked, Failure> {
        let invalid = |field| ErrorCode::InvalidRequest.naming(field);
        let refund_id = item_id(&self.refund_id).ok_or_else(|| invalid("id"))?;
        let expense = item_id(&self.expense_id);
        let expense = expense.ok_or_else(|| invalid("expenseId"))?;
        let draft = RefundDraft::new(expense, self.values.values()?);
        Ok(Asked { refund_id, draft })
    }
}

/// Which refund it is and of what.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct RefundIdentity {
    #[serde(rename = "id")]
    refund: String,
    #[serde(rename = "expenseId")]
    expense: String,
    #[serde(rename = "cardId")]
    card: String,
}

/// What it says.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct RefundFields {
    value: MoneyAmount,
    /// `YYYY-MM-DD`.
    date: String,
    installment_refund: InstallmentRefundKey,
    #[schema(required = true)]
    note: Option<String>,
}

fn voided<S: Serializer>(state: impl Borrow<EntryState>, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_bool(*state.borrow() == EntryState::Voided)
}

/// The statement it is on: that of its date, or of the day it was recorded when the former had
/// closed by then.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct RefundStatement {
    /// Its closing date.
    statement_closing_date: String,
    /// `YYYY-MM`, the month it is called by.
    statement_month: String,
}

/// Where it stands.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct RefundStanding {
    #[serde(flatten)]
    statement: RefundStatement,
    /// A voided refund counts nowhere.
    #[serde(rename = "voided", serialize_with = "voided")]
    #[schema(value_type = bool)]
    state: EntryState,
    version: u64,
}

/// A refund of a card purchase.
#[derive(Serialize, ToSchema)]
pub(super) struct RefundResource {
    #[serde(flatten)]
    identity: RefundIdentity,
    #[serde(flatten)]
    fields: RefundFields,
    #[serde(flatten)]
    standing: RefundStanding,
}

fn fields(found: &RefundProfile) -> RefundFields {
    let details = found.refund().registration().details();
    let terms = details.terms();
    RefundFields {
        value: details.amount().money().into(),
        date: details.date().to_string(),
        installment_refund: terms.rule().into(),
        note: terms.note().map(|note| note.as_str().to_owned()),
    }
}

impl RefundResource {
    pub(super) fn new(found: &RefundProfile, statement: CardStatement) -> Self {
        let registration = found.refund().registration();
        Self {
            identity: RefundIdentity {
                refund: registration.refund_id().to_string(),
                expense: found.purchase().entry_id().to_string(),
                card: registration.card().to_string(),
            },
            fields: fields(found),
            standing: RefundStanding {
                statement: RefundStatement {
                    statement_closing_date: statement.closing().to_string(),
                    statement_month: statement.month().to_string(),
                },
                state: found.refund().state(),
                version: found.version().get().get(),
            },
        }
    }
}
