//! How a refund comes off installments.

use muninn_core::money::{Currency, InstallmentRefund, Money, MoneyError};

const fn brl(minor_units: i64) -> Money {
    Money::new(minor_units, Currency::BRL)
}

fn taken(
    rule: InstallmentRefund,
    mut parts: Vec<Money>,
    amount: i64,
) -> Result<(Vec<i64>, i64), MoneyError> {
    let credit = rule.take(&mut parts, brl(amount))?;
    let left = parts.into_iter().map(Money::minor_units).collect();
    Ok((left, credit.minor_units()))
}

fn three() -> Vec<Money> {
    vec![brl(100), brl(100), brl(100)]
}

#[test]
fn a_credit_leaves_the_installments_alone() {
    let found = taken(InstallmentRefund::Credit, three(), 150).unwrap();
    assert_eq!(found, (vec![100, 100, 100], 150));
}

#[test]
fn cancelling_the_last_reduces_from_the_end() {
    let found = taken(InstallmentRefund::CancelLast, three(), 150).unwrap();
    assert_eq!(found, (vec![100, 50, 0], 0));
}

#[test]
fn cancelling_the_next_reduces_from_the_start() {
    let found = taken(InstallmentRefund::CancelNext, three(), 150).unwrap();
    assert_eq!(found, (vec![0, 50, 100], 0));
}

#[test]
fn spreading_puts_the_remainder_on_the_first() {
    let found = taken(InstallmentRefund::Spread, three(), 100).unwrap();
    assert_eq!(found, (vec![66, 67, 67], 0));
}

#[test]
fn spreading_passes_what_a_small_part_cannot_take_to_the_others() {
    let parts = vec![brl(10), brl(100), brl(100)];
    let found = taken(InstallmentRefund::Spread, parts, 90).unwrap();
    assert_eq!(found, (vec![0, 60, 60], 0));
}

#[test]
fn what_exceeds_the_open_installments_stays_a_credit() {
    for rule in [
        InstallmentRefund::CancelLast,
        InstallmentRefund::CancelNext,
        InstallmentRefund::Spread,
    ] {
        assert_eq!(taken(rule, three(), 350).unwrap(), (vec![0, 0, 0], 50));
    }
}

#[test]
fn every_rule_is_read_back_from_its_word() {
    for rule in [
        InstallmentRefund::Credit,
        InstallmentRefund::CancelLast,
        InstallmentRefund::CancelNext,
        InstallmentRefund::Spread,
    ] {
        assert_eq!(InstallmentRefund::parse(rule.code()), Some(rule));
    }
    assert_eq!(InstallmentRefund::parse("other"), None);
}
