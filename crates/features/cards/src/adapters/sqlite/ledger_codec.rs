//! The stored JSON of the statement events. One wire struct per released version, never changed.

use muninn_core::Uuid;
use muninn_core::event_store::Cause;
use muninn_core::money::Money;
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::domain::{
    Carry, DueDate, Funding, LedgerEvent, PayingAccountId, Payment, PaymentId, PaymentKey,
    Settlement,
};

pub(super) const PAID: &str = "cards.StatementPaymentRecorded";
pub(super) const VOIDED: &str = "cards.StatementPaymentVoided";
pub(super) const DUE_CHANGED: &str = "cards.StatementDueDateChanged";

/// The stored types of the statement events: paid, voided and due date changed.
pub const LEDGER_EVENT_TYPES: [&str; 3] = [PAID, VOIDED, DUE_CHANGED];

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MoneyV1 {
    minor_units: i64,
    currency: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CarryV1 {
    covered: MoneyV1,
    line: MoneyV1,
}

#[derive(Serialize, Deserialize)]
struct KeyV1 {
    payment_id: String,
    closing: String,
}

#[derive(Serialize, Deserialize)]
struct FundingV1 {
    account_id: String,
    date: String,
}

#[derive(Serialize, Deserialize)]
struct SettlementV1 {
    amount: MoneyV1,
    carry: Option<CarryV1>,
}

/// `flatten` rules out `deny_unknown_fields`, so what is left over is collected and refused.
#[derive(Serialize, Deserialize)]
struct PaymentV1 {
    #[serde(flatten)]
    key: KeyV1,
    #[serde(flatten)]
    funding: FundingV1,
    #[serde(flatten)]
    settlement: SettlementV1,
    #[serde(flatten)]
    unknown: Map<String, Value>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct VoidedV1 {
    payment_id: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DueV1 {
    closing: String,
    due: String,
}

fn money(value: Money) -> MoneyV1 {
    MoneyV1 {
        minor_units: value.minor_units(),
        currency: value.currency().code().to_owned(),
    }
}

fn read_money(record: &MoneyV1) -> Result<Money, Cause> {
    Ok(Money::new(record.minor_units, record.currency.parse()?))
}

fn payment(payment: &Payment) -> PaymentV1 {
    let settlement = payment.settlement();
    let carry = settlement.carry().map(|carry| CarryV1 {
        covered: money(carry.covered()),
        line: money(carry.line()),
    });
    PaymentV1 {
        key: KeyV1 {
            payment_id: payment.payment_id().to_string(),
            closing: payment.closing().to_string(),
        },
        funding: FundingV1 {
            account_id: payment.funding().account().to_string(),
            date: payment.funding().date().to_string(),
        },
        settlement: SettlementV1 {
            amount: money(settlement.amount()),
            carry,
        },
        unknown: Map::new(),
    }
}

fn settlement(record: &SettlementV1) -> Result<Settlement, Cause> {
    let carry = record.carry.as_ref().map(|carry| {
        Ok::<_, Cause>(Carry::new(
            read_money(&carry.covered)?,
            read_money(&carry.line)?,
        ))
    });
    let amount = read_money(&record.amount)?;
    Ok(Settlement::new(amount, carry.transpose()?))
}

fn payment_id(text: &str) -> Result<PaymentId, Cause> {
    Ok(PaymentId::from(Uuid::parse_str(text)?))
}

fn paid(json: &[u8]) -> Result<LedgerEvent, Cause> {
    let record: PaymentV1 = serde_json::from_slice(json)?;
    let known = record.unknown.is_empty().then_some(());
    known.ok_or("the event holds an unknown field")?;
    let (key, funding) = (&record.key, &record.funding);
    let key = PaymentKey::new(payment_id(&key.payment_id)?, key.closing.parse()?);
    let account = PayingAccountId::from(Uuid::parse_str(&funding.account_id)?);
    let funding = Funding::new(account, funding.date.parse()?);
    let found = Payment::new(key, funding, settlement(&record.settlement)?);
    Ok(LedgerEvent::PaymentRecorded(found))
}

fn voided(json: &[u8]) -> Result<LedgerEvent, Cause> {
    let record: VoidedV1 = serde_json::from_slice(json)?;
    Ok(LedgerEvent::PaymentVoided(payment_id(&record.payment_id)?))
}

fn due_changed(json: &[u8]) -> Result<LedgerEvent, Cause> {
    let record: DueV1 = serde_json::from_slice(json)?;
    let change = DueDate::new(record.closing.parse()?, record.due.parse()?);
    Ok(LedgerEvent::DueDateChanged(change))
}

fn voiding(payment_id: PaymentId) -> Result<Vec<u8>, serde_json::Error> {
    let payment_id = payment_id.to_string();
    serde_json::to_vec(&VoidedV1 { payment_id })
}

fn dating(change: DueDate) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(&DueV1 {
        closing: change.closing().to_string(),
        due: change.due().to_string(),
    })
}

/// The codec of [`LedgerEvent`].
#[derive(Debug, Clone, Copy, Default)]
pub struct LedgerCodec;

impl EventCodec<LedgerEvent> for LedgerCodec {
    fn encode(&self, event: &LedgerEvent) -> Result<EncodedEvent, Cause> {
        let (event_type, json) = match event {
            LedgerEvent::PaymentRecorded(found) => (PAID, serde_json::to_vec(&payment(found))?),
            LedgerEvent::PaymentVoided(payment_id) => (VOIDED, voiding(*payment_id)?),
            LedgerEvent::DueDateChanged(change) => (DUE_CHANGED, dating(*change)?),
        };
        Ok(EncodedEvent::new(event_type, 1, json))
    }

    fn decode(&self, record: RecordedEvent<'_>) -> Result<LedgerEvent, Cause> {
        let json = record.json();
        match (record.event_type(), record.schema_version()) {
            (PAID, 1) => paid(json),
            (VOIDED, 1) => voided(json),
            (DUE_CHANGED, 1) => due_changed(json),
            _ => Err("unknown statement event".into()),
        }
    }
}
