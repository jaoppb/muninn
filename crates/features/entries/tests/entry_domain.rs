//! What an entry accepts, and how its history folds.

use muninn_core::Uuid;
use muninn_core::event_store::Aggregate as _;
use muninn_core::money::{Currency, Money};
use muninn_entries::domain::{
    AccountId, Amount, Description, Entry, EntryDetails, EntryError, EntryEvent, EntryState,
    ExpenseKind, IncomeKind, InvalidNote, MethodNotAccepted, Note, PaymentMethod, PlaceId, Posting,
    SourceId, TagId, TagSet, TooManyTags,
};

fn details(minor_units: i64) -> Option<EntryDetails<ExpenseKind>> {
    let amount = Amount::new(Money::new(minor_units, Currency::BRL)).ok()?;
    let account = AccountId::from(Uuid::from_u128(1));
    let posting = Posting::new(amount, "2026-02-03".parse().ok()?, account);
    let description = Description::new(PlaceId::from(Uuid::from_u128(2)));
    Some(EntryDetails::new(posting, description))
}

fn tags(count: u128) -> Result<TagSet, TooManyTags> {
    TagSet::new((0..count).map(|number| TagId::from(Uuid::from_u128(number))))
}

#[test]
fn a_value_is_above_zero() {
    let money = |minor_units| Money::new(minor_units, Currency::BRL);
    assert!(Amount::new(money(1)).is_ok());
    assert!(Amount::new(money(0)).is_err());
    assert!(Amount::new(money(-1)).is_err());
}

#[test]
fn a_note_is_trimmed_keeps_line_breaks_and_may_be_blank() {
    let note = Note::parse("  uma\r\nduas  ").unwrap().unwrap();
    assert_eq!(note.as_str(), "uma\nduas");
    assert_eq!(Note::parse(" \n ").unwrap(), None);
}

#[test]
fn a_note_has_at_most_500_characters_and_no_other_control_character() {
    assert!(Note::parse(&"é".repeat(500)).is_ok());
    assert_eq!(Note::parse(&"é".repeat(501)), Err(InvalidNote));
    assert_eq!(Note::parse("a\u{7}b"), Err(InvalidNote));
}

#[test]
fn an_entry_has_at_most_20_tags_and_each_once() {
    assert!(tags(20).is_ok());
    assert_eq!(tags(21), Err(TooManyTags));
    let one = TagId::from(Uuid::from_u128(7));
    assert_eq!(TagSet::new([one, one]).unwrap().iter().count(), 1);
}

#[test]
fn amending_to_the_same_values_is_no_event() {
    let entry = Entry::new(details(100).unwrap());
    assert_eq!(entry.amend(details(100).unwrap()), Ok(None));
    let changed = entry.amend(details(200).unwrap()).unwrap();
    assert_eq!(changed, Some(EntryEvent::Amended(details(200).unwrap())));
}

#[test]
fn a_history_folds_to_the_last_values_and_the_state() {
    let events = [
        EntryEvent::Registered(details(100).unwrap()),
        EntryEvent::Amended(details(200).unwrap()),
        EntryEvent::Voided,
    ];
    let entry = Entry::fold(&events).unwrap().unwrap();
    assert_eq!(entry.state(), EntryState::Voided);
    assert_eq!(entry.details(), &details(200).unwrap());
}

#[test]
fn a_voided_entry_takes_no_change() {
    let voided = Entry::new(details(100).unwrap())
        .after(&EntryEvent::Voided)
        .unwrap();
    assert_eq!(voided.amend(details(200).unwrap()), Err(EntryError::Voided));
    assert_eq!(voided.void(), Err(EntryError::Voided));
}

#[test]
fn nothing_happens_before_the_registration() {
    let history = [EntryEvent::<ExpenseKind>::Voided];
    assert_eq!(Entry::fold(&history), Err(EntryError::Unregistered));
}

const METHODS: [PaymentMethod; 6] = [
    PaymentMethod::Pix,
    PaymentMethod::Boleto(None),
    PaymentMethod::Debit,
    PaymentMethod::Cash,
    PaymentMethod::Ted,
    PaymentMethod::Payroll,
];

#[test]
fn an_expense_takes_every_method_but_payroll() {
    let description = Description::<ExpenseKind>::new(PlaceId::from(Uuid::from_u128(2)));
    for method in METHODS {
        let paid = description.clone().paid_with(Some(method));
        let refused = paid == Err(MethodNotAccepted);
        assert_eq!(refused, method == PaymentMethod::Payroll);
    }
}

#[test]
fn an_income_takes_every_method_but_debit() {
    let description = Description::<IncomeKind>::new(SourceId::from(Uuid::from_u128(2)));
    for method in METHODS {
        let paid = description.clone().paid_with(Some(method));
        let refused = paid == Err(MethodNotAccepted);
        assert_eq!(refused, method == PaymentMethod::Debit);
    }
}
