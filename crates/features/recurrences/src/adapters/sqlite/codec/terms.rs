//! What a recurrence registers, as stored.

use muninn_core::Uuid;
use muninn_core::event_store::Cause;
use muninn_core::money::Money;
use muninn_core::text::Note;
use serde::{Deserialize, Serialize};

use crate::domain::{Amount, Method, Payment, PlaceId, Spending, TagId, TagSet, Terms};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct MoneyV1 {
    minor_units: i64,
    currency: String,
}

impl From<Amount> for MoneyV1 {
    fn from(amount: Amount) -> Self {
        let money = amount.money();
        Self {
            minor_units: money.minor_units(),
            currency: money.currency().code().to_owned(),
        }
    }
}

impl TryFrom<MoneyV1> for Amount {
    type Error = Cause;

    fn try_from(record: MoneyV1) -> Result<Self, Cause> {
        let currency = record.currency.parse()?;
        Ok(Self::new(Money::new(record.minor_units, currency))?)
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum MethodV1 {
    Pix,
    Boleto,
    Debit,
    Cash,
    Ted,
    Payroll,
}

impl From<Method> for MethodV1 {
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

impl From<MethodV1> for Method {
    fn from(method: MethodV1) -> Self {
        match method {
            MethodV1::Pix => Self::Pix,
            MethodV1::Boleto => Self::Boleto,
            MethodV1::Debit => Self::Debit,
            MethodV1::Cash => Self::Cash,
            MethodV1::Ted => Self::Ted,
            MethodV1::Payroll => Self::Payroll,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
enum PaymentV1 {
    Account {
        place_id: String,
        account_id: String,
        method: MethodV1,
    },
    CreditCard {
        place_id: String,
        card_id: String,
    },
    Income {
        source_id: String,
        account_id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        method: Option<MethodV1>,
    },
}

pub(super) fn text(found: impl Into<Uuid>) -> String {
    found.into().to_string()
}

pub(super) fn parsed<T: From<Uuid>>(text: &str) -> Result<T, Cause> {
    Ok(T::from(Uuid::parse_str(text)?))
}

fn spent(place: PlaceId, spending: Spending) -> PaymentV1 {
    match spending {
        Spending::Account { account, method } => PaymentV1::Account {
            place_id: text(place),
            account_id: text(account),
            method: method.into(),
        },
        Spending::Card(card) => PaymentV1::CreditCard {
            place_id: text(place),
            card_id: text(card),
        },
    }
}

impl From<Payment> for PaymentV1 {
    fn from(payment: Payment) -> Self {
        match payment {
            Payment::Spent { place, spending } => spent(place, spending),
            Payment::Received {
                source,
                into,
                method,
            } => Self::Income {
                source_id: text(source),
                account_id: text(into),
                method: method.map(MethodV1::from),
            },
        }
    }
}

fn by_card(place_id: &str, card_id: &str) -> Result<Payment, Cause> {
    Ok(Payment::Spent {
        place: parsed(place_id)?,
        spending: Spending::Card(parsed(card_id)?),
    })
}

impl TryFrom<PaymentV1> for Payment {
    type Error = Cause;

    fn try_from(record: PaymentV1) -> Result<Self, Cause> {
        Ok(match record {
            PaymentV1::Account {
                place_id,
                account_id,
                method,
            } => Self::Spent {
                place: parsed(&place_id)?,
                spending: Spending::Account {
                    account: parsed(&account_id)?,
                    method: method.into(),
                },
            },
            PaymentV1::CreditCard { place_id, card_id } => by_card(&place_id, &card_id)?,
            PaymentV1::Income {
                source_id,
                account_id,
                method,
            } => Self::Received {
                source: parsed(&source_id)?,
                into: parsed(&account_id)?,
                method: method.map(Method::from),
            },
        })
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TermsV1 {
    value: MoneyV1,
    payment: PaymentV1,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    note: Option<String>,
    tag_ids: Vec<String>,
}

impl From<&Terms> for TermsV1 {
    fn from(terms: &Terms) -> Self {
        Self {
            value: terms.value().into(),
            payment: terms.payment().into(),
            note: terms.note().map(|note| note.as_str().to_owned()),
            tag_ids: terms.tags().iter().map(text).collect(),
        }
    }
}

impl TryFrom<TermsV1> for Terms {
    type Error = Cause;

    fn try_from(record: TermsV1) -> Result<Self, Cause> {
        let value = Amount::try_from(record.value)?;
        let note = record.note.map(|text| Note::parse(&text)).transpose()?;
        let ids = record.tag_ids.iter().map(|tag| parsed::<TagId>(tag));
        let tags = TagSet::new(ids.collect::<Result<Vec<_>, _>>()?)?;
        let terms = Self::new(value, record.payment.try_into()?);
        Ok(terms.noted(note.flatten()).tagged(tags))
    }
}
