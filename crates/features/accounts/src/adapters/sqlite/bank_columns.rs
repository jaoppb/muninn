//! An account names its bank in one of two fields, in its records and in its rows: the saved
//! bank, or the institution typed before banks.

use muninn_core::Uuid;
use muninn_core::event_store::Cause;

use crate::domain::{AccountBank, BankId, Institution};

pub(super) fn typed(bank: &AccountBank) -> Option<String> {
    match bank {
        AccountBank::Institution(typed) => Some(typed.as_str().to_owned()),
        AccountBank::Saved(_) => None,
    }
}

pub(super) fn saved(bank: &AccountBank) -> Option<String> {
    match bank {
        AccountBank::Saved(bank_id) => Some(bank_id.to_string()),
        AccountBank::Institution(_) => None,
    }
}

pub(super) fn bank_of(
    institution: Option<String>,
    bank_id: Option<String>,
) -> Result<AccountBank, Cause> {
    match (institution, bank_id) {
        (Some(typed), None) => Ok(AccountBank::Institution(Institution::parse(&typed)?)),
        (None, Some(bank_id)) => {
            let bank_id = BankId::from(Uuid::parse_str(&bank_id)?);
            Ok(AccountBank::Saved(bank_id))
        }
        _ => Err("an opening names one bank or one institution".into()),
    }
}
