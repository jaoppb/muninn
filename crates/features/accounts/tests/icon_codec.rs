//! The icon in the stored events: committed records of each version, and the brand a version 1
//! opening gets from its institution.

use muninn_accounts::adapters::sqlite::AccountCodec;
use muninn_accounts::domain::{
    AccountBank, AccountDetails, AccountEvent, AccountName, BankId, Icon, Institution, Opening,
};
use muninn_core::money::{Currency, Money};
use muninn_shared::store::events::{EncodedEvent, EventCodec as _, RecordedEvent};

const OPENED: &str = "accounts.BankAccountOpened";
const CHANGED: &str = "accounts.BankAccountIconChanged";

fn decoded(event_type: &str, version: u32, json: &[u8]) -> Option<AccountEvent> {
    let record = RecordedEvent::new(event_type, version, json);
    AccountCodec.decode(record).ok()
}

fn details(name: &str, institution: &str, icon: Option<&str>) -> Option<AccountDetails> {
    let balance = Money::new(-2500, Currency::BRL);
    let opening = Opening::new(balance, "2026-01-31".parse().ok()?);
    let name = AccountName::parse(name).ok()?;
    let institution = AccountBank::Institution(Institution::parse(institution).ok()?);
    let icon = icon.map(Icon::parse).transpose().ok()?;
    Some(AccountDetails::new(name, institution, opening).drawn(icon))
}

fn opened(institution: &str, icon: Option<&str>) -> Option<AccountEvent> {
    details("Conta corrente", institution, icon).map(AccountEvent::Opened)
}

fn record_v1(institution: &str) -> String {
    format!(
        r#"{{"name":"Conta corrente","institution":"{institution}","opening_balance":{{"minor_units":-2500,"currency":"BRL"}},"opening_date":"2026-01-31"}}"#
    )
}

#[test]
fn an_opening_of_version_2_keeps_its_icon() {
    let fixture = include_bytes!("fixtures/accounts.BankAccountOpened.v2.json");
    assert_eq!(decoded(OPENED, 2, fixture), opened("Inter", Some("wallet")));
}

#[test]
fn an_opening_of_version_2_names_its_bank() {
    let fixture = include_bytes!("fixtures/accounts.BankAccountOpened.v2.bank.json");
    let found = decoded(OPENED, 2, fixture);
    let Some(AccountEvent::Opened(details)) = &found else {
        panic!("not an opening");
    };
    let bank_id = "0198c0de-0000-7000-8000-0000000000e1".parse().ok();
    let bank = bank_id.map(|uuid: muninn_core::Uuid| AccountBank::Saved(BankId::from(uuid)));
    assert_eq!(Some(details.bank()), bank.as_ref());
    let written = AccountCodec.encode(&found.unwrap()).unwrap();
    assert_eq!(
        written,
        EncodedEvent::new(OPENED, 2, fixture.trim_ascii_end().to_vec())
    );
}

#[test]
fn an_opening_of_version_2_names_one_bank_or_one_institution() {
    let both =
        record_v1("Inter").replace('{', r#"{"bank_id":"0198c0de-0000-7000-8000-0000000000e1","#);
    assert_eq!(decoded(OPENED, 2, both.as_bytes()), None);
    let neither = record_v1("Inter").replace(r#""institution":"Inter","#, "");
    assert_eq!(decoded(OPENED, 2, neither.as_bytes()), None);
}

#[test]
fn a_change_of_icon_of_version_1_decodes() {
    let fixture = include_bytes!("fixtures/accounts.BankAccountIconChanged.v1.json");
    let expected = AccountEvent::IconChanged(Icon::parse("savings").ok());
    assert_eq!(decoded(CHANGED, 1, fixture), Some(expected));
}

#[test]
fn no_icon_is_absent_from_the_record() {
    let cleared = AccountCodec
        .encode(&AccountEvent::IconChanged(None))
        .unwrap();
    assert_eq!(cleared, EncodedEvent::new(CHANGED, 1, b"{}".to_vec()));
    let event = opened("Inter", None).unwrap();
    let json = record_v1("Inter").into_bytes();
    assert_eq!(
        AccountCodec.encode(&event).unwrap(),
        EncodedEvent::new(OPENED, 2, json)
    );
}

const BRANDED: [(&str, &str); 16] = [
    ("Banco do Brasil", "brand-banco-do-brasil"),
    ("BB", "brand-banco-do-brasil"),
    ("Bradesco", "brand-bradesco"),
    ("Banco Bradesco", "brand-bradesco"),
    ("Flash", "brand-flash"),
    ("iCloud", "brand-icloud"),
    ("Inter", "brand-inter"),
    ("Banco Inter", "brand-inter"),
    ("Itaú", "brand-itau"),
    ("banco  ITAÚ", "brand-itau"),
    ("Itaú Unibanco", "brand-itau"),
    ("Netflix", "brand-netflix"),
    ("Nubank", "brand-nubank"),
    ("Nu", "brand-nubank"),
    ("Nu Bank", "brand-nubank"),
    ("Spotify", "brand-spotify"),
];

#[test]
fn an_opening_of_version_1_gets_the_brand_of_its_institution() {
    for (institution, brand) in BRANDED {
        let found = decoded(OPENED, 1, record_v1(institution).as_bytes());
        assert_eq!(found, opened(institution, Some(brand)), "{institution}");
    }
}

#[test]
fn another_institution_of_version_1_gets_no_icon() {
    let found = decoded(OPENED, 1, record_v1("Nubank Cartão").as_bytes());
    assert_eq!(found, opened("Nubank Cartão", None));
}

#[test]
fn an_unknown_key_field_or_version_is_refused() {
    assert_eq!(decoded(CHANGED, 1, br#"{"icon":"landmark"}"#), None);
    assert_eq!(decoded(CHANGED, 1, br#"{"name":"x"}"#), None);
    let with_icon = include_bytes!("fixtures/accounts.BankAccountOpened.v2.json");
    assert_eq!(decoded(OPENED, 1, with_icon), None);
    let extra = record_v1("Inter").replace('{', r#"{"colour":"red","#);
    assert_eq!(decoded(OPENED, 2, extra.as_bytes()), None);
    assert_eq!(decoded(OPENED, 3, record_v1("Inter").as_bytes()), None);
}
