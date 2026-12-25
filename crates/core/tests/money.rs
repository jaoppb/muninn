//! Money and currency behaviour.

use std::num::NonZeroU16;

use muninn_core::money::{Currency, Money, MoneyError, UnknownCurrency};
use proptest::prelude::*;

const fn brl(minor_units: i64) -> Money {
    Money::new(minor_units, Currency::BRL)
}

fn sum(parts: &[Money]) -> Result<Money, MoneyError> {
    parts
        .iter()
        .try_fold(brl(0), |total, part| total.checked_add(*part))
}

fn shares(minor_units: i64, parts: u16) -> Vec<i64> {
    NonZeroU16::new(parts)
        .map_or_else(Vec::new, |parts| brl(minor_units).split(parts))
        .into_iter()
        .map(Money::minor_units)
        .collect()
}

proptest! {
    #[test]
    fn a_split_always_sums_to_the_whole(amount: i64, parts in 1_u16..=600) {
        let parts = NonZeroU16::new(parts).unwrap();
        let split = brl(amount).split(parts);
        prop_assert_eq!(split.len(), usize::from(parts.get()));
        prop_assert_eq!(sum(&split), Ok(brl(amount)));
    }

    #[test]
    fn only_the_first_part_of_a_split_differs(amount: i64, parts in 2_u16..=600) {
        let split = shares(amount, parts);
        let (first, rest) = split.split_first().unwrap();
        prop_assert!(rest.iter().all(|share| Some(share) == rest.first()));
        prop_assert!(rest.iter().all(|share| first.unsigned_abs() >= share.unsigned_abs()));
    }

    #[test]
    fn adding_then_subtracting_loses_no_minor_unit(left: i64, right: i64) {
        match brl(left).checked_add(brl(right)) {
            Ok(total) => prop_assert_eq!(total.checked_sub(brl(right)), Ok(brl(left))),
            Err(error) => {
                prop_assert_eq!(error, MoneyError::Overflow);
                prop_assert_eq!(left.checked_add(right), None);
            }
        }
    }

    #[test]
    fn negating_twice_gives_the_same_amount(amount in (i64::MIN + 1)..=i64::MAX) {
        let back = brl(amount).checked_neg().and_then(Money::checked_neg);
        prop_assert_eq!(back, Ok(brl(amount)));
    }
}

#[test]
fn the_first_part_takes_the_whole_remainder() {
    assert_eq!(shares(100, 3), [34, 33, 33]);
    assert_eq!(shares(11, 4), [5, 2, 2, 2]);
}

#[test]
fn a_negative_split_mirrors_the_positive_one() {
    assert_eq!(shares(-100, 3), [-34, -33, -33]);
}

#[test]
fn a_split_smaller_than_its_parts_leaves_zeros() {
    assert_eq!(shares(2, 3), [2, 0, 0]);
}

#[test]
fn different_currencies_are_never_combined() {
    let dollars = Money::new(1, "USD".parse().unwrap());
    let mismatch = MoneyError::CurrencyMismatch {
        left: Currency::BRL,
        right: dollars.currency(),
    };
    assert_eq!(brl(1).checked_add(dollars), Err(mismatch));
    assert_eq!(brl(1).checked_sub(dollars), Err(mismatch));
}

#[test]
fn results_out_of_range_are_refused() {
    assert_eq!(brl(i64::MIN).checked_neg(), Err(MoneyError::Overflow));
    assert_eq!(brl(i64::MIN).checked_sub(brl(1)), Err(MoneyError::Overflow));
}

#[test]
fn only_iso_4217_codes_are_currencies() {
    for code in ["AED", "BRL", "USD", "ZWG"] {
        assert_eq!(code.parse::<Currency>().map(Currency::code), Ok(code));
    }
    for code in ["XYZ", "brl", "BR", ""] {
        assert_eq!(code.parse::<Currency>(), Err(UnknownCurrency));
    }
    assert_eq!(Currency::default(), Currency::BRL);
}

#[test]
fn the_offered_currencies_are_the_ones_a_person_can_hold() {
    let offered: Vec<_> = Currency::offered().map(Currency::code).collect();
    assert_eq!(offered.len(), 155);
    assert!(offered.is_sorted());
    for code in ["BRL", "CUP", "XAF", "XCD", "XCG", "XOF", "XPF"] {
        assert!(offered.contains(&code), "{code}");
    }
}

#[test]
fn funds_and_codes_with_no_minor_unit_are_accepted_and_not_offered() {
    let hidden = "BOV CHE CHW CLF COU MXV USN UYI UYW XAD \
        XAG XAU XBA XBB XBC XBD XDR XPD XPT XSU XTS XUA XXX";
    for code in hidden.split_whitespace() {
        let currency: Result<Currency, _> = code.parse();
        assert!(currency.is_ok(), "{code}");
        assert!(
            Currency::offered().all(|offered| offered.code() != code),
            "{code}"
        );
    }
}
