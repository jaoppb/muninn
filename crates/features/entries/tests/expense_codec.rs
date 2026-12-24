//! Every released version of the expense events has a committed record that must decode forever.

use muninn_core::Uuid;
use muninn_core::money::{Currency, InstallmentCount, InstallmentPlan, Money};
use muninn_entries::adapters::sqlite::ExpenseCodec;
use muninn_entries::domain::{
    AccountId, Amount, CardId, Description, EntryDetails, EntryEvent, ExpenseKind, Note,
    PaymentMethod, PlaceId, Posting, TagId, TagSet,
};
use muninn_shared::store::events::{EventCodec as _, RecordedEvent};

fn decoded(event_type: &str, json: &[u8]) -> Option<EntryEvent<ExpenseKind>> {
    decoded_at(1, event_type, json)
}

fn decoded_at(version: u32, event_type: &str, json: &[u8]) -> Option<EntryEvent<ExpenseKind>> {
    let record = RecordedEvent::new(event_type, version, json);
    ExpenseCodec.decode(record).ok()
}

type Outcome<T> = Result<T, Box<dyn std::error::Error>>;

fn typed<T: From<Uuid>>(last: &str) -> Outcome<T> {
    let text = format!("0198c0de-0000-7000-8000-0000000000{last}");
    Ok(T::from(Uuid::parse_str(&text)?))
}

fn details(minor_units: i64, date: &str) -> Outcome<EntryDetails<ExpenseKind>> {
    let amount = Amount::new(Money::new(minor_units, Currency::BRL))?;
    let account: AccountId = typed("a1")?;
    let posting = Posting::new(amount, date.parse()?, account);
    let description = Description::new(typed::<PlaceId>("b1")?);
    Ok(EntryDetails::new(posting, description))
}

fn full() -> Outcome<EntryDetails<ExpenseKind>> {
    let plain = details(4590, "2026-02-03")?;
    let tags = TagSet::new([typed::<TagId>("c1")?])?;
    let described = Description::new(typed::<PlaceId>("b1")?)
        .noted(Note::parse("Feira\nda semana")?)
        .tagged(tags);
    Ok(EntryDetails::new(*plain.posting(), described))
}

#[test]
fn expense_registered_v1_decodes() {
    let fixture = include_bytes!("fixtures/entries.ExpenseRegistered.v1.json");
    let expected = EntryEvent::Registered(full().unwrap());
    assert_eq!(
        decoded("entries.ExpenseRegistered", fixture),
        Some(expected)
    );
}

#[test]
fn expense_amended_and_voided_v1_decode() {
    let amended = include_bytes!("fixtures/entries.ExpenseAmended.v1.json");
    let voided = include_bytes!("fixtures/entries.ExpenseVoided.v1.json");
    let expected = EntryEvent::Amended(details(100, "2026-02-04").unwrap());
    assert_eq!(decoded("entries.ExpenseAmended", amended), Some(expected));
    assert_eq!(
        decoded("entries.ExpenseVoided", voided),
        Some(EntryEvent::Voided)
    );
}

#[test]
fn an_unknown_field_or_version_is_refused() {
    let extra = RecordedEvent::new("entries.ExpenseVoided", 1, br#"{"why":"x"}"#);
    assert!(ExpenseCodec.decode(extra).is_err());
    let fixture = include_str!("fixtures/entries.ExpenseAmended.v1.json");
    let coloured = fixture.replacen('{', r#"{"colour":"red","#, 1);
    let extra = RecordedEvent::new("entries.ExpenseAmended", 1, coloured.as_bytes());
    assert!(ExpenseCodec.decode(extra).is_err());
    let later = RecordedEvent::new("entries.ExpenseVoided", 2, b"{}");
    assert!(ExpenseCodec.decode(later).is_err());
}

fn paid(
    details: &EntryDetails<ExpenseKind>,
    method: PaymentMethod,
) -> Outcome<EntryDetails<ExpenseKind>> {
    let description = details.description().clone().paid_with(Some(method))?;
    Ok(EntryDetails::new(*details.posting(), description))
}

#[test]
fn expense_registered_and_amended_v2_decode() {
    let registered = include_bytes!("fixtures/entries.ExpenseRegistered.v2.json");
    let amended = include_bytes!("fixtures/entries.ExpenseAmended.v2.json");
    let first = paid(
        &full().unwrap(),
        PaymentMethod::Boleto(Some("2026-02-10".parse().unwrap())),
    )
    .unwrap();
    let last = paid(&details(100, "2026-02-04").unwrap(), PaymentMethod::Debit).unwrap();
    assert_eq!(
        decoded_at(2, "entries.ExpenseRegistered", registered),
        Some(EntryEvent::Registered(first))
    );
    assert_eq!(
        decoded_at(2, "entries.ExpenseAmended", amended),
        Some(EntryEvent::Amended(last))
    );
}

#[test]
fn a_version_two_record_of_expense_refuses_what_it_does_not_know() {
    let fixture = include_str!("fixtures/entries.ExpenseAmended.v2.json");
    let coloured = fixture.replacen('{', r#"{"colour":"red","#, 1);
    let coloured = decoded_at(2, "entries.ExpenseAmended", coloured.as_bytes());
    assert_eq!(coloured, None);
    let stray = fixture.replacen(r#""method":{"#, r#""method":{"colour":"red","#, 1);
    let stray = decoded_at(2, "entries.ExpenseAmended", stray.as_bytes());
    assert_eq!(stray, None);
}

#[test]
fn expense_registered_and_amended_v3_decode() {
    let registered = include_bytes!("fixtures/entries.ExpenseRegistered.v3.json");
    let amended = include_bytes!("fixtures/entries.ExpenseAmended.v3.json");
    let plain = full().unwrap();
    let card: CardId = typed("d1").unwrap();
    let posting = *plain.posting();
    let carded = Posting::new(posting.amount(), posting.date(), card);
    let first = EntryDetails::new(carded, plain.description().clone());
    let last = paid(&details(100, "2026-02-04").unwrap(), PaymentMethod::Debit).unwrap();
    assert_eq!(
        decoded_at(3, "entries.ExpenseRegistered", registered),
        Some(EntryEvent::Registered(first))
    );
    assert_eq!(
        decoded_at(3, "entries.ExpenseAmended", amended),
        Some(EntryEvent::Amended(last))
    );
}

#[test]
fn a_version_three_record_refuses_a_card_with_a_method_and_what_it_does_not_know() {
    let fixture = include_str!("fixtures/entries.ExpenseRegistered.v3.json");
    let method = fixture.replacen(r#""method":null"#, r#""method":{"type":"pix"}"#, 1);
    let stray = fixture.replacen(r#""card_id""#, r#""colour":"red","card_id""#, 1);
    for text in [method, stray] {
        let found = decoded_at(3, "entries.ExpenseRegistered", text.as_bytes());
        assert_eq!(found, None);
    }
}

fn carded_in(installments: u16) -> Outcome<EntryDetails<ExpenseKind>> {
    let plain = full()?;
    let posting = *plain.posting();
    let card: CardId = typed("d1")?;
    let count = InstallmentCount::new(installments).ok_or("bad count")?;
    let posting = Posting::new(posting.amount(), posting.date(), card);
    let posting = posting.in_installments(InstallmentPlan::over(count));
    Ok(EntryDetails::new(posting, plain.description().clone()))
}

#[test]
fn expense_registered_and_amended_v4_decode() {
    let registered = include_bytes!("fixtures/entries.ExpenseRegistered.v4.json");
    let amended = include_bytes!("fixtures/entries.ExpenseAmended.v4.json");
    let first = carded_in(3).unwrap();
    let kept = InstallmentCount::new(1).unwrap();
    let last = first.cancelled_after(kept).unwrap();
    assert_eq!(
        decoded_at(4, "entries.ExpenseRegistered", registered),
        Some(EntryEvent::Registered(first))
    );
    assert_eq!(
        decoded_at(4, "entries.ExpenseAmended", amended),
        Some(EntryEvent::Amended(last))
    );
}

#[test]
fn a_version_four_record_refuses_too_many_installments_and_what_it_does_not_know() {
    let fixture = include_str!("fixtures/entries.ExpenseRegistered.v4.json");
    let many = fixture.replacen(r#""installments":3"#, r#""installments":25"#, 1);
    let stray = fixture.replacen(r#""card_id""#, r#""colour":"red","card_id""#, 1);
    for text in [many, stray] {
        let found = decoded_at(4, "entries.ExpenseRegistered", text.as_bytes());
        assert_eq!(found, None);
    }
}
