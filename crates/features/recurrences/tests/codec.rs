//! Every released event version has a committed record that must decode forever.

use muninn_core::Uuid;
use muninn_core::calendar::{CalendarDate, Weekday};
use muninn_core::money::{Currency, Money};
use muninn_core::text::Note;
use muninn_recurrences::adapters::sqlite::{EVENT_TYPES, RecurrenceCodec};
use muninn_recurrences::domain::{
    Amount, Boundary, DayOfMonth, FallsOn, Interval, Limit, Method, Payment, PlaceId, Plan,
    RecurrenceEvent, Rule, SourceId, Span, Spending, TagId, TagSet, Terms, Times, Version,
};
use muninn_shared::store::events::{EventCodec as _, RecordedEvent};

#[cfg(test)]
fn decoded(event_type: &str, json: &[u8]) -> Option<RecurrenceEvent> {
    let record = RecordedEvent::new(event_type, 1, json);
    RecurrenceCodec.decode(record).ok()
}

#[cfg(test)]
fn day(text: &str) -> CalendarDate {
    text.parse().unwrap()
}

#[cfg(test)]
fn numbered<T: From<Uuid>>(last: u8) -> T {
    let text = format!("019a0000-0000-7000-8000-00000000000{last}");
    T::from(Uuid::parse_str(&text).unwrap())
}

#[cfg(test)]
fn amount(minor_units: i64) -> Amount {
    Amount::new(Money::new(minor_units, Currency::BRL)).unwrap()
}

#[cfg(test)]
fn declared() -> RecurrenceEvent {
    let payment = Payment::Spent {
        place: numbered::<PlaceId>(1),
        spending: Spending::Account {
            account: numbered(2),
            method: Method::Pix,
        },
    };
    let tags = TagSet::new([numbered::<TagId>(3)]).unwrap();
    let terms = Terms::new(amount(5000), payment)
        .noted(Note::parse("Rent").unwrap())
        .tagged(tags);
    let falls_on = FallsOn::Day(DayOfMonth::new(10).unwrap());
    let rule = Rule::new(Interval::new(1).unwrap(), falls_on);
    let limit = Limit::Times(Times::new(12).unwrap());
    let span = Span::new(day("2027-01-10"), day("2027-01-10"), Boundary::OldDate);
    RecurrenceEvent::Declared {
        day: day("2027-01-05"),
        version: Version::new(span, Plan::new(rule, terms, limit)),
    }
}

#[cfg(test)]
fn edited() -> RecurrenceEvent {
    let payment = Payment::Received {
        source: numbered::<SourceId>(1),
        into: numbered(2),
        method: None,
    };
    let rule = Rule::new(Interval::new(2).unwrap(), FallsOn::Weekday(Weekday::Friday));
    let limit = Limit::Until(day("2027-12-31"));
    let span = Span::new(day("2027-03-01"), day("2027-03-01"), Boundary::NewDate);
    let plan = Plan::new(rule, Terms::new(amount(900), payment), limit);
    RecurrenceEvent::Edited(Version::new(span, plan))
}

#[test]
fn recurrence_declared_v1_decodes() {
    let fixture = include_bytes!("fixtures/recurrences.RecurrenceDeclared.v1.json");
    let found = decoded("recurrences.RecurrenceDeclared", fixture);
    assert_eq!(found, Some(declared()));
}

#[test]
fn recurrence_edited_v1_decodes() {
    let fixture = include_bytes!("fixtures/recurrences.RecurrenceEdited.v1.json");
    let found = decoded("recurrences.RecurrenceEdited", fixture);
    assert_eq!(found, Some(edited()));
}

#[test]
fn recurrence_paused_resumed_and_ended_v1_decode() {
    let seen = day("2027-04-02");
    let fixture = include_bytes!("fixtures/recurrences.RecurrencePaused.v1.json");
    let found = decoded("recurrences.RecurrencePaused", fixture);
    assert_eq!(found, Some(RecurrenceEvent::Paused(seen)));
    let fixture = include_bytes!("fixtures/recurrences.RecurrenceResumed.v1.json");
    let found = decoded("recurrences.RecurrenceResumed", fixture);
    assert_eq!(found, Some(RecurrenceEvent::Resumed(seen)));
    let fixture = include_bytes!("fixtures/recurrences.RecurrenceEnded.v1.json");
    let found = decoded("recurrences.RecurrenceEnded", fixture);
    assert_eq!(found, Some(RecurrenceEvent::Ended(seen)));
}

#[test]
fn an_unknown_field_type_or_version_is_refused() {
    for event_type in EVENT_TYPES {
        let extra = br#"{"day":"2027-04-02","extra":1}"#;
        assert_eq!(decoded(event_type, extra), None);
    }
    assert_eq!(decoded("recurrences.Renamed", b"{}"), None);
    let later = RecordedEvent::new("recurrences.RecurrenceEnded", 2, br#"{"day":"2027-04-02"}"#);
    assert!(RecurrenceCodec.decode(later).is_err());
}
