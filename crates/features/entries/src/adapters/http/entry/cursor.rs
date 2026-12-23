//! The cursor of the entry list. Clients pass it back as they got it.

use crate::adapters::http::wire::item_id;
use crate::application::{EntryPosition, ListedKind};

/// The text of the cursor at `position`.
pub(super) fn write(position: EntryPosition) -> String {
    let kind = match position.kind() {
        ListedKind::Expense => "expense",
        ListedKind::Income => "income",
    };
    format!("{}_{}_{kind}", position.date(), position.entry_id())
}

/// The position `text` names, `None` when it is not a cursor.
pub(super) fn read(text: &str) -> Option<EntryPosition> {
    let (date, rest) = text.split_once('_')?;
    let (entry_id, kind) = rest.split_once('_')?;
    let kind = match kind {
        "expense" => ListedKind::Expense,
        "income" => ListedKind::Income,
        _ => return None,
    };
    let date = date.parse().ok()?;
    Some(EntryPosition::new(date, item_id(entry_id)?, kind))
}
