//! The rules of names and of the account itself.

use muninn_accounts::domain::{
    AccountBank, AccountDetails, AccountError, AccountEvent, AccountName, AccountState,
    BankAccount, Icon, Institution, Opening,
};
use muninn_core::event_store::Aggregate as _;
use muninn_core::money::{Currency, Money};

fn name(text: &str) -> Option<AccountName> {
    AccountName::parse(text).ok()
}

fn opening(minor_units: i64, currency: Currency) -> Option<Opening> {
    let balance = Money::new(minor_units, currency);
    Some(Opening::new(balance, "2026-01-01".parse().ok()?))
}

fn account() -> Option<BankAccount> {
    let institution = AccountBank::Institution(Institution::parse("Inter").ok()?);
    let opening = opening(10, Currency::BRL)?;
    let details = AccountDetails::new(name("Conta")?, institution, opening);
    Some(BankAccount::new(details))
}

#[test]
fn a_name_is_trimmed_and_holds_1_to_100_characters() {
    assert_eq!(name("  Conta  ").unwrap().as_str(), "Conta");
    assert_eq!(
        name(&"é".repeat(100)).unwrap().as_str().chars().count(),
        100
    );
    for refused in ["", "   ", "a\nb", &"a".repeat(101)] {
        assert!(AccountName::parse(refused).is_err(), "{refused:?}");
        assert!(Institution::parse(refused).is_err(), "{refused:?}");
    }
}

#[test]
fn an_archived_account_refuses_every_change() {
    let archived = account().unwrap().after(&AccountEvent::Archived).unwrap();
    let refused = Err(AccountError::Archived);
    assert_eq!(archived.rename(name("Outra").unwrap()), refused);
    assert_eq!(
        archived.correct(opening(1, Currency::BRL).unwrap()),
        refused
    );
    assert_eq!(archived.archive(), Err(AccountError::Archived));
}

#[test]
fn the_currency_of_an_account_never_changes() {
    let dollars = opening(10, "USD".parse().unwrap()).unwrap();
    let outcome = account().unwrap().correct(dollars);
    assert_eq!(outcome, Err(AccountError::CurrencyMismatch));
}

#[test]
fn the_same_name_or_opening_is_no_change() {
    let account = account().unwrap();
    assert_eq!(account.rename(name("Conta").unwrap()), Ok(None));
    let same = opening(10, Currency::BRL).unwrap();
    assert_eq!(account.correct(same), Ok(None));
}

#[test]
fn a_history_must_start_with_one_opening() {
    let archived = [AccountEvent::Archived];
    assert_eq!(BankAccount::fold(&archived), Err(AccountError::Unopened));
    let twice = [
        AccountEvent::Opened(account().unwrap().details().clone()),
        AccountEvent::Opened(account().unwrap().details().clone()),
    ];
    assert_eq!(BankAccount::fold(&twice), Err(AccountError::OpenedTwice));
}

#[test]
fn an_archived_account_still_changes_its_icon() {
    let archived = account().unwrap().after(&AccountEvent::Archived).unwrap();
    let gift = Icon::parse("gift").ok();
    let event = archived.change_icon(gift).unwrap();
    let drawn = archived.after(&event).unwrap();
    assert_eq!(drawn.details().icon(), gift);
    assert_eq!(drawn.state(), AccountState::Archived);
    assert_eq!(drawn.change_icon(gift), None);
}
