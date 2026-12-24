//! The label, currency, closing and due days of each card.

use muninn_cards::events::{CardDetails, CardEvent};
use muninn_core::calendar::CalendarDate;
use muninn_core::color::Color;
use muninn_core::event_store::Cause;
use muninn_core::icon::Icon;
use muninn_shared::store::events::StreamPosition;
use rusqlite::{Transaction, params};

/// An event of a card and the day it happened.
pub(super) struct Dated {
    day: CalendarDate,
    event: CardEvent,
}

impl Dated {
    pub(super) const fn new(day: CalendarDate, event: CardEvent) -> Self {
        Self { day, event }
    }
}

const PUT: &str = "INSERT INTO reports_card_cycles (card_id, version, owner_id, changed_on,
         closing_day, due_day)
     VALUES (?1, ?2, ?3, ?4, ?5, ?6)";

fn name(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    details: &CardDetails,
) -> Result<(), Cause> {
    let row = params![
        stream.stream_id().to_string(),
        stream.owner().to_string(),
        details.name().as_str(),
        details.limit().money().currency().code(),
        details.bank().bank_id().to_string(),
    ];
    let query = "INSERT INTO reports_cards (card_id, owner_id, name, currency, archived, bank_id)
                 VALUES (?1, ?2, ?3, ?4, 0, ?5)
                 ON CONFLICT (card_id) DO UPDATE SET name = ?3, bank_id = ?5";
    transaction.execute(query, row)?;
    Ok(())
}

fn archive(transaction: &Transaction<'_>, stream: &StreamPosition) -> Result<(), Cause> {
    let query = "UPDATE reports_cards SET archived = 1 WHERE card_id = ?1";
    transaction.execute(query, [stream.stream_id().to_string()])?;
    Ok(())
}

/// Sets the icon of a card that was already named.
fn redraw(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    icon: Option<Icon>,
) -> Result<(), Cause> {
    let row = params![icon.map(Icon::key), stream.stream_id().to_string()];
    transaction.execute("UPDATE reports_cards SET icon = ?1 WHERE card_id = ?2", row)?;
    Ok(())
}

fn retint(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    color: Option<Color>,
) -> Result<(), Cause> {
    let row = params![color.map(Color::key), stream.stream_id().to_string()];
    transaction.execute(
        "UPDATE reports_cards SET color = ?1 WHERE card_id = ?2",
        row,
    )?;
    Ok(())
}

pub(super) fn apply(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    dated: &Dated,
) -> Result<(), Cause> {
    let details = match &dated.event {
        CardEvent::Registered(registration) => registration.details(),
        CardEvent::Edited(details) => details,
        CardEvent::Archived => return archive(transaction, stream),
        CardEvent::IconChanged(icon) => return redraw(transaction, stream, *icon),
        CardEvent::ColorChanged(color) => return retint(transaction, stream, *color),
    };
    name(transaction, stream, details)?;
    if let CardEvent::Registered(registration) = &dated.event {
        redraw(transaction, stream, registration.icon())?;
        retint(transaction, stream, registration.color())?;
    }
    let row = params![
        stream.stream_id().to_string(),
        i64::try_from(stream.version().get().get())?,
        stream.owner().to_string(),
        dated.day.to_string(),
        details.cycle().closing().get(),
        details.cycle().due().get(),
    ];
    transaction.execute(PUT, row)?;
    Ok(())
}
