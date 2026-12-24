//! The closing and due days of each card.

use muninn_cards::events::CardEvent;
use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::Cause;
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

pub(super) fn apply(
    transaction: &Transaction<'_>,
    stream: &StreamPosition,
    dated: &Dated,
) -> Result<(), Cause> {
    let (CardEvent::Registered(details) | CardEvent::Edited(details)) = &dated.event else {
        return Ok(());
    };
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
