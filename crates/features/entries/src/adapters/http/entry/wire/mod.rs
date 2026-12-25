//! The JSON of requests and responses about entries. What the kinds share is here.

mod charge;
mod expense;
mod income;
mod list;
mod method;
mod paid_body;
mod paid_from;

use muninn_core::calendar::CalendarDate;
use muninn_core::money::Money;
use muninn_shared::http::{ErrorCode, Failure, MoneyAmount, MoneyInput, Timestamp};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use utoipa::ToSchema;

use super::super::wire::item_id;
use crate::application::CardStatement;
use crate::domain::{
    AccountId, Amount, Description, EntryKind, EntryProfile, Note, Posting, RefundBalance, TagId,
    TagSet,
};

use charge::{ChargeFields, ChargeInput};
pub(super) use expense::{AmendExpenseBody, ExpenseResource, RegisterExpenseBody};
pub(super) use income::{AmendIncomeBody, IncomeResource, RegisterIncomeBody};
pub(super) use list::{EntryList, EntryResource};
use method::{PaymentMethodBody, PaymentMethodInput};

/// What an answer about a card entry reads from the card and from its refunds.
#[derive(Debug, Clone, Copy)]
pub(super) struct CardFacts {
    statement: Option<CardStatement>,
    balance: Option<RefundBalance>,
}

impl CardFacts {
    pub(super) const fn new(
        statement: Option<CardStatement>,
        balance: Option<RefundBalance>,
    ) -> Self {
        Self { statement, balance }
    }
}

/// What moves the balance, as sent.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct PostingInput {
    /// Above zero, in the currency of the account.
    value: MoneyInput,
    /// `YYYY-MM-DD`.
    date: String,
    /// The bank account that paid or received.
    account_id: String,
}

/// The fields a body holds that the API does not know. `deny_unknown_fields` does not work with
/// `flatten`, so they are collected and refused.
#[derive(Default, Deserialize)]
pub(super) struct Unknown(Map<String, Value>);

/// What moves the balance.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct PostingFields {
    #[serde(rename = "id")]
    entry_id: String,
    value: MoneyAmount,
    /// `YYYY-MM-DD`.
    date: String,
    account_id: String,
}

/// Where the entry stands.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct StandingFields {
    /// When it was voided, `null` while it counts. A voided entry keeps its values and counts
    /// nowhere.
    #[schema(required = true)]
    voided_at: Option<Timestamp>,
    version: u64,
}

impl<K: EntryKind> From<&EntryProfile<K>> for PostingFields {
    fn from(found: &EntryProfile<K>) -> Self {
        let posting = found.entry().details().posting();
        Self {
            entry_id: found.key().entry_id().to_string(),
            value: posting.amount().money().into(),
            date: posting.date().to_string(),
            account_id: posting
                .paid_from()
                .account()
                .map_or_else(String::new, |account| account.to_string()),
        }
    }
}

impl<K: EntryKind> From<&EntryProfile<K>> for StandingFields {
    fn from(found: &EntryProfile<K>) -> Self {
        Self {
            voided_at: found.voided_at().map(Timestamp::from),
            version: found.version().get().get(),
        }
    }
}

/// The id in `text`, or the refusal of `field`.
fn id_of<I: From<muninn_core::Uuid>>(text: &str, field: &str) -> Result<I, Failure> {
    item_id(text).ok_or_else(|| ErrorCode::InvalidRequest.naming(field))
}

impl Unknown {
    fn refuse(&self) -> Result<(), Failure> {
        let first = self.0.keys().next();
        first.map_or(Ok(()), |name| Err(ErrorCode::InvalidRequest.naming(name)))
    }

    /// The same for the fields of the object `parent`.
    fn refuse_in(&self, parent: &str) -> Result<(), Failure> {
        let first = self.0.keys().next();
        let refused = |name| ErrorCode::InvalidRequest.naming(&format!("{parent}.{name}"));
        first.map_or(Ok(()), |name| Err(refused(name)))
    }
}

/// The value sent, refusing an unknown currency and one not above zero.
fn amount_of(value: &MoneyInput) -> Result<Amount, Failure> {
    let money = Money::try_from(value);
    let money = money.map_err(|_| ErrorCode::UnknownCurrency.naming("value"))?;
    Amount::new(money).map_err(|_| ErrorCode::InvalidAmount.naming("value"))
}

/// The date sent.
fn day_of(date: &str) -> Result<CalendarDate, Failure> {
    date.parse()
        .map_err(|_| ErrorCode::InvalidRequest.naming("date"))
}

impl PostingInput {
    fn posting(&self) -> Result<Posting, Failure> {
        let (amount, date) = (amount_of(&self.value)?, day_of(&self.date)?);
        let account: AccountId = id_of(&self.account_id, "accountId")?;
        Ok(Posting::new(amount, date, account))
    }
}

/// `description` with the note and the tags sent.
fn annotated<K: EntryKind>(
    description: Description<K>,
    note: Option<&str>,
    tag_ids: Option<&[String]>,
) -> Result<Description<K>, Failure> {
    let note = note.map(Note::parse).transpose();
    let note = note.map_err(|_| ErrorCode::InvalidNote.naming("note"))?;
    let sent = tag_ids.iter().copied().flatten();
    let tags = sent.map(|text| id_of::<TagId>(text, "tagIds"));
    let tags = TagSet::new(tags.collect::<Result<Vec<_>, _>>()?);
    let tags = tags.map_err(|_| ErrorCode::TooManyTags.naming("tagIds"))?;
    Ok(description.noted(note.flatten()).tagged(tags))
}

/// The method of a description, as sent back.
fn method_of<K: EntryKind>(description: &Description<K>) -> Option<PaymentMethodBody> {
    description.method().map(PaymentMethodBody::from)
}

/// The note of a description, as sent back.
fn note_of<K: EntryKind>(description: &Description<K>) -> Option<String> {
    description.note().map(|note| note.as_str().to_owned())
}

/// The tags of a description, as sent back.
fn tag_ids_of<K: EntryKind>(description: &Description<K>) -> Vec<String> {
    description
        .tags()
        .iter()
        .map(|tag| tag.to_string())
        .collect()
}
