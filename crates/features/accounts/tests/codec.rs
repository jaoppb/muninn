//! Every released event version has a committed record that must decode forever.

use muninn_accounts::adapters::sqlite::AccountCodec;
use muninn_accounts::domain::{
    AccountBank, AccountDetails, AccountEvent, AccountName, Institution, Opening,
};
use muninn_core::money::{Currency, Money};
use muninn_shared::store::events::{EventCodec as _, RecordedEvent};

fn decoded(event_type: &str, json: &[u8]) -> Option<AccountEvent> {
    let record = RecordedEvent::new(event_type, 1, json);
    AccountCodec.decode(record).ok()
}

fn name(text: &str) -> Option<AccountName> {
    AccountName::parse(text).ok()
}

fn opening(balance: (i64, &str), date: &str) -> Option<Opening> {
    let currency: Currency = balance.1.parse().ok()?;
    let balance = Money::new(balance.0, currency);
    Some(Opening::new(balance, date.parse().ok()?))
}

#[test]
fn bank_account_opened_v1_decodes() {
    let fixture = include_bytes!("fixtures/accounts.BankAccountOpened.v1.json");
    let details = AccountDetails::new(
        name("Conta corrente").unwrap(),
        AccountBank::Institution(Institution::parse("Inter").unwrap()),
        opening((-2500, "BRL"), "2026-01-31").unwrap(),
    )
    .drawn(muninn_accounts::domain::Icon::parse("brand-inter").ok());
    let found = decoded("accounts.BankAccountOpened", fixture);
    assert_eq!(found, Some(AccountEvent::Opened(details)));
}

#[test]
fn bank_account_renamed_v1_decodes() {
    let fixture = include_bytes!("fixtures/accounts.BankAccountRenamed.v1.json");
    let found = decoded("accounts.BankAccountRenamed", fixture);
    assert_eq!(
        found,
        Some(AccountEvent::Renamed(name("Poupança").unwrap()))
    );
}

#[test]
fn opening_balance_corrected_and_archived_v1_decode() {
    let corrected = include_bytes!("fixtures/accounts.OpeningBalanceCorrected.v1.json");
    let expected = AccountEvent::OpeningCorrected(opening((1000, "USD"), "2026-02-01").unwrap());
    let found = decoded("accounts.OpeningBalanceCorrected", corrected);
    assert_eq!(found, Some(expected));
    let archived = include_bytes!("fixtures/accounts.BankAccountArchived.v1.json");
    let found = decoded("accounts.BankAccountArchived", archived);
    assert_eq!(found, Some(AccountEvent::Archived));
}

#[test]
fn an_unknown_field_or_version_is_refused() {
    let extra = br#"{"name":"x","colour":"red"}"#;
    assert_eq!(decoded("accounts.BankAccountRenamed", extra), None);
    assert_eq!(decoded("accounts.BankAccountArchived", br#"{"a":1}"#), None);
    let later = RecordedEvent::new("accounts.BankAccountArchived", 2, b"{}");
    assert!(AccountCodec.decode(later).is_err());
}
