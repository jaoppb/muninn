//! The stored JSON of the installment refund rule of a card.

use muninn_core::event_store::Cause;
use muninn_core::money::InstallmentRefund;
use serde::{Deserialize, Serialize};

use crate::domain::CardEvent;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct InstallmentRefundChangedV1 {
    installment_refund: String,
}

pub(super) fn parsed_rule(code: &str) -> Result<InstallmentRefund, Cause> {
    InstallmentRefund::parse(code).ok_or_else(|| "unknown installment refund".into())
}

/// What a registration stores: nothing for the default.
pub(super) fn stored_rule(rule: InstallmentRefund) -> Option<String> {
    let chosen = rule != InstallmentRefund::default();
    chosen.then(|| rule.code().to_owned())
}

pub(super) fn read_rule(code: Option<String>) -> Result<InstallmentRefund, Cause> {
    let found = code.map(|code| parsed_rule(&code)).transpose()?;
    Ok(found.unwrap_or_default())
}

pub(super) fn decode_ruled(json: &[u8]) -> Result<CardEvent, Cause> {
    let record: InstallmentRefundChangedV1 = serde_json::from_slice(json)?;
    parsed_rule(&record.installment_refund).map(CardEvent::InstallmentRefundChanged)
}

pub(super) fn ruled(rule: InstallmentRefund) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(&InstallmentRefundChangedV1 {
        installment_refund: rule.code().to_owned(),
    })
}
