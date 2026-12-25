//! [`EntryListing`] over the read models.

use rusqlite::{Connection, Row, params};

use super::method::column;
use super::row::{SELECT, profile};
use crate::adapters::sqlite::port_error;
use crate::adapters::sqlite::refund::of_purchases;
use crate::application::{
    EntryListing, EntryPosition, EntryQuery, ListedEntry, ListedKind, ListedState, PageRefunds,
    PortError, Purchases,
};
use crate::domain::SearchKey;
use muninn_shared::store::Store;

/// The column of [`SELECT`] that holds the kind.
const KIND_COLUMN: usize = 11;

/// An absent value admits everything. The names of places and sources are folded as notes are.
const WHERE: &str = "WHERE owner_id = ?1
    AND (?2 IS NULL OR date >= ?2)
    AND (?3 IS NULL OR date <= ?3)
    AND (?4 IS NULL AND ?14 IS NULL
        OR account_id IN (SELECT value FROM json_each(?4))
        OR card_id IN (SELECT value FROM json_each(?14)))
    AND (?5 IS NULL OR EXISTS (SELECT 1 FROM entries_entry_tags AS tagged
        WHERE tagged.kind = entries.kind AND tagged.entry_id = entries.entry_id
        AND tagged.tag_id IN (SELECT value FROM json_each(?5))))
    AND (?6 IS NULL OR kind = ?6)
    AND (?7 IS NULL OR (voided_at IS NOT NULL) = ?7)
    AND (?8 IS NULL OR instr(note_key, ?8) > 0 OR instr(CASE kind
        WHEN 'expense' THEN (SELECT name_key FROM entries_places
            WHERE place_id = counterparty_id)
        ELSE (SELECT name_key FROM entries_sources WHERE source_id = counterparty_id)
        END, ?8) > 0)
    AND (?9 IS NULL OR (date, entry_id, kind) < (?9, ?10, ?11))
    AND (?13 IS NULL OR coalesce(method, 'none') IN (SELECT value FROM json_each(?13)))
    ORDER BY date DESC, entry_id DESC, kind DESC LIMIT ?12";

/// Both kinds of entries in the database of the event store.
#[derive(Debug, Clone)]
pub struct SqliteListing {
    store: Store,
}

impl SqliteListing {
    /// Over `store`, which must have the slice's migrations and read models.
    #[must_use]
    pub const fn new(store: Store) -> Self {
        Self { store }
    }
}

const fn kind_name(kind: ListedKind) -> &'static str {
    match kind {
        ListedKind::Expense => "expense",
        ListedKind::Income => "income",
    }
}

const fn voided(state: ListedState) -> Option<bool> {
    match state {
        ListedState::Active => Some(false),
        ListedState::Voided => Some(true),
        ListedState::All => None,
    }
}

/// `ids` as a JSON array, `None` when there are none.
fn array(ids: impl Iterator<Item = impl ToString>) -> Option<String> {
    let ids: Vec<_> = ids
        .map(|named| serde_json::Value::from(named.to_string()))
        .collect();
    (!ids.is_empty()).then(|| serde_json::Value::from(ids).to_string())
}

fn listed(row: &Row<'_>) -> rusqlite::Result<ListedEntry> {
    if row.get::<_, String>(KIND_COLUMN)? == kind_name(ListedKind::Expense) {
        profile(row).map(ListedEntry::Expense)
    } else {
        profile(row).map(ListedEntry::Income)
    }
}

/// The cursor as the three values compared, all absent on the first page.
struct After {
    date: Option<String>,
    entry_id: Option<String>,
    kind: Option<&'static str>,
}

fn after(cursor: Option<EntryPosition>) -> After {
    After {
        date: cursor.map(|last| last.date().to_string()),
        entry_id: cursor.map(|last| last.entry_id().to_string()),
        kind: cursor.map(|last| kind_name(last.kind())),
    }
}

fn select(connection: &Connection, query: &EntryQuery) -> rusqlite::Result<Vec<ListedEntry>> {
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
        criteria.selection().kind().map(kind_name),
        voided(criteria.selection().state()),
        criteria.search().map(SearchKey::as_str),
        after.date,
        after.entry_id,
        after.kind,
        query.reach(),
        array(among.methods().map(|method| method.map_or("none", column))),
        array(among.cards()),
    ];
    let entries = statement.query_map(values, listed)?;
    entries.collect()
}

impl EntryListing for SqliteListing {
    async fn refunds(&self, purchases: Purchases) -> Result<PageRefunds, PortError> {
        let found = self
            .store
            .call(move |connection| of_purchases(connection, &purchases));
        found.await.map(PageRefunds::new).map_err(port_error)
    }

    async fn list(&self, query: EntryQuery) -> Result<Vec<ListedEntry>, PortError> {
        let found = self
            .store
            .call(move |connection| select(connection, &query));
        found.await.map_err(port_error)
    }
}
