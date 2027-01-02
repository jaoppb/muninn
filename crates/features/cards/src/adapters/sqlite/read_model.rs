//! `cards.credit_cards`: one row per card, from the card's own events.

use muninn_core::calendar::Instant;
use muninn_core::color::Color;
use muninn_core::event_store::Cause;
use muninn_core::icon::Icon;
use muninn_core::money::InstallmentRefund;
use muninn_shared::store::events::{
    EventCodec as _, RecordedEvent, StoredEvent, StoredPayload, StreamPosition,
};
use muninn_shared::store::read_models::ReadModel;
use rusqlite::{Transaction, params};

use super::codec::{ARCHIVED, CardCodec, EDITED, REDRAWN, REGISTERED, RULED, TINTED};
use super::cycles;
use crate::domain::{
    CardDetails, CardEvent, CycleChange, LastFour, ProductKey, Registration, Revision,
};

/// The read model of credit cards.
#[derive(Debug, Clone, Copy, Default)]
pub struct CardsReadModel;

fn decoded(event: &StoredEvent) -> Result<CardEvent, Cause> {
    let kind = event.envelope().kind();
    let StoredPayload::Json(json) = event.payload() else {
        return Err("the record of the card is gone".into());
    };
    let record = RecordedEvent::new(kind.event_type(), kind.schema_version(), json);
    CardCodec.decode(record)
}

fn insert(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    registration: &Registration,
) -> Result<(), Cause> {
    let details = registration.details();
    let limit = details.limit().money();
    let row = params![
        stream.stream_id().to_string(),
        stream.owner().to_string(),
        details.name().as_str(),
        details.bank().bank_id().to_string(),
        limit.minor_units(),
        limit.currency().code(),
        details.cycle().closing().get(),
        details.cycle().due().get(),
        i64::try_from(stream.version().get().get())?,
        registration.icon().map(Icon::key),
        details.bank().product().map(ProductKey::as_str),
        details.bank().last_four().map(LastFour::as_str),
        registration.color().map(Color::key),
        registration.installment_refund().code(),
    ];
    let query = "INSERT INTO cards_credit_cards (card_id, owner_id, name, bank_id,
                 limit_minor_units, currency, closing_day, due_day, version, icon,
                 product, last_four, color, installment_refund)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)";
    transaction.execute(query, row)?;
    Ok(())
}

/// The currency never changes, so it is not written again.
fn replace(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    details: &CardDetails,
) -> Result<(), Cause> {
    let row = params![
        details.name().as_str(),
        details.bank().bank_id().to_string(),
        details.limit().money().minor_units(),
        details.cycle().closing().get(),
        details.cycle().due().get(),
        i64::try_from(stream.version().get().get())?,
        stream.stream_id().to_string(),
        details.bank().product().map(ProductKey::as_str),
        details.bank().last_four().map(LastFour::as_str),
    ];
    let query = "UPDATE cards_credit_cards SET name = ?1, bank_id = ?2, limit_minor_units = ?3,
                 closing_day = ?4, due_day = ?5, version = ?6, product = ?8, last_four = ?9
                 WHERE card_id = ?7";
    transaction.execute(query, row)?;
    Ok(())
}

fn archive(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    since: Instant,
) -> Result<(), Cause> {
    let row = params![
        since.unix_millis(),
        i64::try_from(stream.version().get().get())?,
        stream.stream_id().to_string(),
    ];
    let query = "UPDATE cards_credit_cards SET archived_at = ?1, version = ?2 WHERE card_id = ?3";
    transaction.execute(query, row)?;
    Ok(())
}

fn redraw(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    icon: Option<Icon>,
) -> Result<(), Cause> {
    let row = params![
        icon.map(Icon::key),
        i64::try_from(stream.version().get().get())?,
        stream.stream_id().to_string(),
    ];
    let query = "UPDATE cards_credit_cards SET icon = ?1, version = ?2 WHERE card_id = ?3";
    transaction.execute(query, row)?;
    Ok(())
}

fn retint(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    color: Option<Color>,
) -> Result<(), Cause> {
    let row = params![
        color.map(Color::key),
        i64::try_from(stream.version().get().get())?,
        stream.stream_id().to_string(),
    ];
    let query = "UPDATE cards_credit_cards SET color = ?1, version = ?2 WHERE card_id = ?3";
    transaction.execute(query, row)?;
    Ok(())
}

fn rerule(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    rule: InstallmentRefund,
) -> Result<(), Cause> {
    let row = params![
        rule.code(),
        i64::try_from(stream.version().get().get())?,
        stream.stream_id().to_string(),
    ];
    let query = "UPDATE cards_credit_cards SET installment_refund = ?1, version = ?2
                 WHERE card_id = ?3";
    transaction.execute(query, row)?;
    Ok(())
}

fn registered(
    transaction: &Transaction<'_>,
    event: &StoredEvent,
    registration: &Registration,
) -> Result<(), Cause> {
    insert(transaction, event.envelope().stream(), registration)?;
    let happened = event.envelope().context().occurred_at();
    let cycle = registration.details().cycle();
    let change = CycleChange::new(happened.utc_date(), cycle);
    cycles::record(transaction, event, change)
}

fn edited(
    transaction: &Transaction<'_>,
    event: &StoredEvent,
    revision: &Revision,
) -> Result<(), Cause> {
    let details = revision.details();
    replace(transaction, event.envelope().stream(), details)?;
    let day = revision.day(event.envelope().context().occurred_at());
    let change = CycleChange::new(day, details.cycle());
    cycles::record(transaction, event, change)
}

impl ReadModel for CardsReadModel {
    fn name(&self) -> &'static str {
        "cards.credit_cards"
    }

    fn revision(&self) -> u32 {
        7
    }

    fn event_types(&self) -> &'static [&'static str] {
        &[REGISTERED, EDITED, ARCHIVED, REDRAWN, TINTED, RULED]
    }

    fn apply(&self, transaction: &Transaction<'_>, event: &StoredEvent) -> Result<(), Cause> {
        let stream = event.envelope().stream();
        let happened = event.envelope().context().occurred_at();
        match decoded(event)? {
            CardEvent::Registered(registration) => registered(transaction, event, &registration),
            CardEvent::Edited(revision) => edited(transaction, event, &revision),
            CardEvent::Archived => archive(transaction, stream, happened),
            CardEvent::IconChanged(icon) => redraw(transaction, stream, icon),
            CardEvent::ColorChanged(color) => retint(transaction, stream, color),
            CardEvent::InstallmentRefundChanged(rule) => rerule(transaction, stream, rule),
        }
    }

    fn reset(&self, transaction: &Transaction<'_>) -> Result<(), Cause> {
        transaction.execute("DELETE FROM cards_cycles", [])?;
        transaction.execute("DELETE FROM cards_credit_cards", [])?;
        Ok(())
    }
}
