//! Installment plans: how a card purchase splits over statements.

use muninn_core::money::{Currency, InstallmentCount, InstallmentPlan, Money};
use proptest::prelude::*;

const fn brl(minor_units: i64) -> Money {
    Money::new(minor_units, Currency::BRL)
}

/// `value` installments, one when it is out of range.
fn count(value: u16) -> InstallmentCount {
    InstallmentCount::new(value).unwrap_or(InstallmentCount::ONE)
}

fn plan(value: u16) -> InstallmentPlan {
    InstallmentPlan::over(count(value))
}

fn minor(parts: &[Money]) -> Vec<i64> {
    parts.iter().map(|part| part.minor_units()).collect()
}

proptest! {
    #[test]
    fn installments_always_sum_to_the_total(total in 1_i64..=i64::MAX, parts in 1_u16..=24) {
        let split = plan(parts).parts(brl(total));
        let sum = split.iter().try_fold(brl(0), |sum, part| sum.checked_add(*part));
        prop_assert_eq!(split.len(), usize::from(parts));
        prop_assert_eq!(sum, Ok(brl(total)));
    }

    #[test]
    fn a_cut_plan_keeps_the_first_parts(total in 24_i64..=1_000_000, parts in 2_u16..=24, keep in 1_u16..=23) {
        prop_assume!(keep < parts);
        let whole = plan(parts).parts(brl(total));
        let left = plan(parts).cut_after(brl(total), count(keep)).unwrap();
        let (billed, cut) = (left.billed(), left.plan());
        let kept: Vec<Money> = whole.iter().take(usize::from(keep)).copied().collect();
        let sum = kept.iter().try_fold(brl(0), |sum, part| sum.checked_add(*part));
        prop_assert_eq!(sum, Ok(billed));
        prop_assert_eq!(cut.parts(billed), kept);
        prop_assert_eq!(cut.total(billed), brl(total));
    }
}

#[test]
fn a_count_is_from_one_to_twenty_four() {
    assert!(InstallmentCount::new(0).is_none());
    assert!(InstallmentCount::new(25).is_none());
    assert_eq!(count(24).get(), 24);
}

#[test]
fn the_first_installment_takes_the_remainder() {
    assert_eq!(minor(&plan(3).parts(brl(100))), [34, 33, 33]);
}

#[test]
fn a_plan_fits_only_an_amount_that_gives_every_part_a_minor_unit() {
    assert!(plan(3).fits(brl(3)));
    assert!(!plan(3).fits(brl(2)));
}

#[test]
fn a_cut_keeps_at_least_one_part_and_less_than_all() {
    assert!(plan(3).cut_after(brl(300), count(3)).is_none());
    let left = plan(3).cut_after(brl(300), count(2)).unwrap();
    let (billed, cut) = (left.billed(), left.plan());
    assert_eq!(billed, brl(200));
    assert_eq!(cut.cancelled_after(), Some(count(2)));
    assert_eq!(cut.count(), count(3));
    assert!(cut.cut_after(billed, count(2)).is_none());
}
