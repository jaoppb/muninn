//! The list of transfers over the read model.

use rusqlite::{Connection, params};

use super::transfer_row::{SELECT, profile};
use crate::application::{ListedState, TransferPosition, TransferQuery};
use crate::domain::{SearchKey, TransferProfile};

/// An absent value admits everything.
const WHERE: &str = "WHERE owner_id = ?1
    AND (?2 IS NULL OR date >= ?2)
    AND (?3 IS NULL OR date <= ?3)
    AND (?4 IS NULL OR source_account_id IN (SELECT value FROM json_each(?4))
        OR destination_account_id IN (SELECT value FROM json_each(?4)))
    AND (?5 IS NULL OR EXISTS (SELECT 1 FROM accounts_transfer_tags AS tagged
        WHERE tagged.transfer_id = transfers.transfer_id
        AND tagged.tag_id IN (SELECT value FROM json_each(?5))))
    AND (?6 IS NULL OR (voided_at IS NOT NULL) = ?6)
    AND (?7 IS NULL OR instr(note_key, ?7) > 0)
    AND (?8 IS NULL OR (date, transfer_id) < (?8, ?9))
    ORDER BY date DESC, transfer_id DESC LIMIT ?10";

/// `ids` as a JSON array, `None` when there are none.
fn array(ids: impl Iterator<Item = impl ToString>) -> Option<String> {
    let ids: Vec<_> = ids
        .map(|named| serde_json::Value::from(named.to_string()))
        .collect();
    (!ids.is_empty()).then(|| serde_json::Value::from(ids).to_string())
}

/// The cursor as the two values compared, both absent on the first page.
struct After {
    date: Option<String>,
    transfer_id: Option<String>,
}

fn after(cursor: Option<TransferPosition>) -> After {
    After {
        date: cursor.map(|last| last.date().to_string()),
        transfer_id: cursor.map(|last| last.transfer_id().to_string()),
    }
}

/// The `voided` flag to keep to, `None` for both.
const fn voided(state: ListedState) -> Option<bool> {
    match state {
        ListedState::Active => Some(false),
        ListedState::Voided => Some(true),
        ListedState::All => None,
    }
}

pub(super) fn select(
    connection: &Connection,
    query: &TransferQuery,
) -> rusqlite::Result<Vec<TransferProfile>> {
    let criteria = query.criteria();
    let (period, among) = (criteria.period(), criteria.accounts_and_tags());
    let after = after(query.cursor());
    let mut statement = connection.prepare(&format!("{SELECT} {WHERE}"))?;
    let values = params![
        query.owner().to_string(),
        period.first().map(|date| date.to_string()),
        period.last().map(|date| date.to_string()),
        array(among.accounts()),
        array(among.tags()),
        voided(criteria.state()),
        criteria.search().map(SearchKey::as_str),
        after.date,
        after.transfer_id,
        query.reach(),
    ];
    let transfers = statement.query_map(values, profile)?;
    transfers.collect()
}
