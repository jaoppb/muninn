//! What both listings must answer: every filter, alone and combined.

use std::cmp::Reverse;

use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_entries::application::{
    Among, Criteria, EntryQuery, ListedKind, ListedState, PageSize, Period, Selection,
};
use muninn_entries::domain::{EntryId, EntryState, SearchKey};
use muninn_shared::ids::UuidV7Ids;

use super::entry_list_both::{memory_both, sqlite_both};
use super::entry_list_fixture::{Fixture, PLACES, SOURCES, Spec, fixture};
use super::entry_list_support::{Draft, Ledger, ids};
use super::support::{Outcome, ensure, run, user};

/// One value of every filter.
#[derive(Clone, Copy, Debug)]
struct Asked {
    period: (Option<&'static str>, Option<&'static str>),
    accounts: &'static [usize],
    tags: &'static [usize],
    kind: Option<ListedKind>,
    state: ListedState,
    search: &'static str,
}

const PERIODS: [(Option<&str>, Option<&str>); 4] = [
    (None, None),
    (Some("2026-02-01"), None),
    (None, Some("2026-02-15")),
    (Some("2026-02-01"), Some("2026-02-15")),
];
const SOME: [&[usize]; 3] = [&[], &[0], &[0, 1]];
const KINDS: [Option<ListedKind>; 3] = [None, Some(ListedKind::Expense), Some(ListedKind::Income)];
const STATES: [ListedState; 3] = [ListedState::Active, ListedState::Voided, ListedState::All];
/// Blank, a place, a source, a note, both a name and a note, and nothing.
const SEARCHES: [&str; 6] = [
    "  ",
    "FEIRA DO ZE",
    "salario acme",
    "pao  de queijo",
    "pa",
    "xyz",
];

fn crossed<V: Copy>(all: &[Asked], values: &[V], set: fn(Asked, V) -> Asked) -> Vec<Asked> {
    all.iter()
        .flat_map(|asked| values.iter().map(move |value| set(*asked, *value)))
        .collect()
}

fn every_combination() -> Vec<Asked> {
    let first = Asked {
        period: PERIODS[0],
        accounts: &[],
        tags: &[],
        kind: None,
        state: ListedState::Active,
        search: "",
    };
    let all = crossed(&[first], &PERIODS, |asked, period| Asked {
        period,
        ..asked
    });
    let all = crossed(&all, &SOME, |asked, accounts| Asked { accounts, ..asked });
    let all = crossed(&all, &SOME, |asked, tags| Asked { tags, ..asked });
    let all = crossed(&all, &KINDS, |asked, kind| Asked { kind, ..asked });
    let all = crossed(&all, &STATES, |asked, state| Asked { state, ..asked });
    crossed(&all, &SEARCHES, |asked, search| Asked { search, ..asked })
}

fn fold(text: &str) -> String {
    let spaced = text.split_whitespace().collect::<Vec<_>>().join(" ");
    spaced
        .to_lowercase()
        .replace(['á', 'ã'], "a")
        .replace('é', "e")
}

fn found_in(entry: &Spec, search: &str) -> bool {
    let name = match entry.kind {
        ListedKind::Expense => PLACES[entry.name],
        ListedKind::Income => SOURCES[entry.name],
    };
    let wanted = fold(search);
    fold(name).contains(&wanted) || entry.note.is_some_and(|note| fold(note).contains(&wanted))
}

fn in_state(entry: &Spec, state: ListedState) -> bool {
    match state {
        ListedState::Active => entry.state == EntryState::Active,
        ListedState::Voided => entry.state == EntryState::Voided,
        ListedState::All => true,
    }
}

/// Whether the fixture says `entry` meets `asked`.
fn meets(entry: &Spec, asked: &Asked) -> bool {
    let (first, last) = asked.period;
    first.is_none_or(|first| first <= entry.date)
        && last.is_none_or(|last| entry.date <= last)
        && (asked.accounts.is_empty() || asked.accounts.contains(&entry.account))
        && (asked.tags.is_empty() || asked.tags.iter().any(|tag| entry.tags.contains(tag)))
        && asked.kind.is_none_or(|kind| kind == entry.kind)
        && in_state(entry, asked.state)
        && found_in(entry, asked.search)
}

fn criteria(fixture: &Fixture, asked: &Asked) -> Outcome<Criteria> {
    let date = |text: Option<&str>| text.map(str::parse).transpose();
    let period = Period::new(date(asked.period.0)?, date(asked.period.1)?);
    let among = Among::new(
        asked.accounts.iter().map(|one| fixture.accounts[*one]),
        asked.tags.iter().map(|one| fixture.tags[*one]),
    );
    let criteria = Criteria::new(Selection::new(asked.kind, asked.state));
    Ok(criteria
        .within(period.ok_or("period")?)
        .among(among)
        .matching(SearchKey::parse(asked.search)))
}

fn expected(fixture: &Fixture, asked: &Asked) -> Vec<EntryId> {
    let made = fixture.made.iter();
    let mut met: Vec<_> = made.filter(|(_, entry)| meets(entry, asked)).collect();
    met.sort_by_key(|(entry_id, entry)| Reverse((entry.date, *entry_id, entry.kind)));
    met.into_iter().map(|(entry_id, _)| *entry_id).collect()
}

async fn every_filter_and_their_combinations<L: Ledger>(ledger: L) -> Outcome<()> {
    let fixture = fixture(&ledger).await?;
    for asked in every_combination() {
        let query = EntryQuery::new(fixture.owner, criteria(&fixture, &asked)?);
        let found = ids(&ledger, query).await?;
        ensure!(found == expected(&fixture, &asked), format!("{asked:?}"))?;
    }
    Ok(())
}

/// An expense and an income of `owner` under one id and date.
async fn twins<L: Ledger>(ledger: &L, owner: UserId) -> Outcome<()> {
    let account = ledger.account(owner);
    let entry_id: EntryId = UuidV7Ids.generate();
    for kind in [ListedKind::Expense, ListedKind::Income] {
        let mut draft = Draft::new(owner, account, "2026-02-01");
        draft.kind = kind;
        draft.entry_id = entry_id;
        draft.counterparty = ledger.named(&draft, "Um").await?;
        ledger.add(&draft).await?;
    }
    Ok(())
}

async fn a_shared_id_is_listed_twice<L: Ledger>(ledger: L) -> Outcome<()> {
    let owner = user();
    twins(&ledger, owner).await?;
    let one = PageSize::new(1).ok_or("size")?;
    let query = EntryQuery::new(owner, Criteria::default()).sized(one);
    let first = ledger.page(query.clone()).await?;
    let cursor = first.next().ok_or("next")?;
    ensure!(cursor.kind() == ListedKind::Income, "income first on a tie")?;
    let rest = ledger.page(query.after(Some(cursor))).await?;
    let second = rest.items().first().map(|item| item.position().kind());
    let last = second == Some(ListedKind::Expense) && rest.next().is_none();
    ensure!(last, "then the expense")
}

#[test]
fn every_filter_combines_in_memory() {
    run(every_filter_and_their_combinations(memory_both()))
        .unwrap()
        .unwrap();
}

#[test]
fn every_filter_combines_on_sqlite() {
    let both = sqlite_both().unwrap();
    run(every_filter_and_their_combinations(both))
        .unwrap()
        .unwrap();
}

#[test]
fn a_shared_id_lists_twice_in_memory() {
    run(a_shared_id_is_listed_twice(memory_both()))
        .unwrap()
        .unwrap();
}

#[test]
fn a_shared_id_lists_twice_on_sqlite() {
    let both = sqlite_both().unwrap();
    run(a_shared_id_is_listed_twice(both)).unwrap().unwrap();
}
