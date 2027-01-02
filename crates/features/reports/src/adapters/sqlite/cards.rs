//! The label, currency, closing and due days of each card.

use muninn_cards::events::{CardDetails, CardEvent};
use muninn_core::calendar::{CalendarDate, Instant};
use muninn_core::color::Color;
use muninn_core::event_store::Cause;
use muninn_core::icon::Icon;
use muninn_shared::store::events::StreamPosition;
use rusqlite::{Transaction, params};

use super::dated::Dated;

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
    let query = "INSERT INTO reports_cards (card_id, owner_id, name, currency, bank_id)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT (card_id) DO UPDATE SET name = ?3, bank_id = ?5";
    transaction.execute(query, row)?;
    Ok(())
}

fn archive(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    since: Instant,
) -> Result<(), Cause> {
    let row = params![since.unix_millis(), stream.stream_id().to_string()];
    transaction.execute(
        "UPDATE reports_cards SET archived_at = ?1 WHERE card_id = ?2",
        row,
    )?;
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

/// The values of a card and the day it took them.
#[derive(Clone, Copy)]
struct Set<'event> {
    details: &'event CardDetails,
    day: CalendarDate,
}

/// Records the closing and due days `details` have from `changed_on` on.
fn cycle(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    set: Set<'_>,
) -> Result<(), Cause> {
    let Set { details, day } = set;
    let row = params![
        stream.stream_id().to_string(),
        i64::try_from(stream.version().get().get())?,
        stream.owner().to_string(),
        day.to_string(),
        details.cycle().closing().get(),
        details.cycle().due().get(),
    ];
    transaction.execute(PUT, row)?;
    Ok(())
}

pub(super) fn apply(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    dated: &Dated<CardEvent>,
) -> Result<(), Cause> {
    let mut changed_on = dated.happened().utc_date();
    let details = match dated.event() {
        CardEvent::Registered(registration) => registration.details(),
        CardEvent::Edited(revision) => {
            changed_on = revision.day(dated.happened());
            revision.details()
        }
        CardEvent::Archived => return archive(transaction, stream, dated.happened()),
        CardEvent::IconChanged(icon) => return redraw(transaction, stream, *icon),
        CardEvent::ColorChanged(color) => return retint(transaction, stream, *color),
        CardEvent::InstallmentRefundChanged(_) => return Ok(()),
    };
    name(transaction, stream, details)?;
    if let CardEvent::Registered(registration) = dated.event() {
        redraw(transaction, stream, registration.icon())?;
        retint(transaction, stream, registration.color())?;
    }
    let set = Set {
        details,
        day: changed_on,
    };
    cycle(transaction, stream, set)
}
