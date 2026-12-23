//! What both listings must answer: every filter, alone and combined.

use std::cmp::Reverse;

use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_entries::application::{
    Among, Criteria, EntryListing, EntryQuery, ListedKind, ListedState, PageSize, Period, Selection,
};
use muninn_entries::domain::{AccountId, EntryId, SearchKey, TagId};
use muninn_shared::ids::UuidV7Ids;

use super::entry_list_support::{Both, Draft, MemoryBoth, SqliteBoth, memory_both, sqlite_both};
use super::support::{Outcome, ensure, run, user};

/// An entry of the fixture: what the expectation is computed from.
struct Spec {
    kind: ListedKind,
    date: &'static str,
    account: usize,
    tags: &'static [usize],
    voided: bool,
    name: usize,
    note: Option<&'static str>,
}

const fn spec(kind: ListedKind, date: &'static str, account: usize, name: usize) -> Spec {
    Spec {
        kind,
        date,
        account,
        tags: &[],
        voided: false,
        name,
        note: None,
    }
}

const PLACES: [&str; 2] = ["Feira do Zé", "Padaria"];
const SOURCES: [&str; 2] = ["Salário  ACME", "Freelance"];

fn specs() -> Vec<Spec> {
    use ListedKind::{Expense, Income};
    let mut all = vec![
        spec(Expense, "2026-01-31", 0, 0),
        spec(Expense, "2026-02-01", 1, 1),
        spec(Expense, "2026-02-15", 0, 1),
        spec(Expense, "2026-02-28", 0, 0),
        spec(Income, "2026-02-01", 0, 0),
        spec(Income, "2026-02-15", 1, 1),
        spec(Income, "2026-03-01", 1, 0),
        spec(Expense, "2026-03-01", 1, 0),
    ];
    let tags: [&[usize]; 8] = [&[0], &[1], &[0, 1], &[], &[0], &[1], &[], &[0]];
    for (entry, tags) in all.iter_mut().zip(tags) {
        entry.tags = tags;
    }
    all[2].note = Some("Pão  de\nqueijo");
    all[3].voided = true;
    all[5].note = Some("Café com pão");
    all[6].voided = true;
    all
}

/// The ids of the fixture's accounts and tags, and what was registered.
struct Fixture {
    owner: UserId,
    accounts: [AccountId; 2],
    tags: [TagId; 2],
    made: Vec<(EntryId, Spec)>,
}

async fn fixture<R, P, S, Q, T, L>(both: &Both<R, P, S, Q, T, L>) -> Outcome<Fixture>
where
    Both<R, P, S, Q, T, L>: Seeds,
    L: EntryListing,
{
    let owner = user();
    let accounts = [both.account(owner), both.account(owner)];
    let tags = [both.new_tag(owner).await?, both.new_tag(owner).await?];
    let names = both.names(owner).await?;
    let mut made = Vec::new();
    for entry in specs() {
        let draft = Draft {
            owner,
            account: accounts[entry.account],
            counterparty: names[usize::from(entry.kind == ListedKind::Income)][entry.name],
            date: entry.date,
            tags: entry.tags.iter().map(|tag| tags[*tag]).collect(),
            note: entry.note,
        };
        let id: EntryId = UuidV7Ids.generate();
        both.seed(id, &draft, &entry).await?;
        made.push((id, entry));
    }
    Ok(Fixture {
        owner,
        accounts,
        tags,
        made,
    })
}

/// Writing through whichever book a kind has.
pub(super) trait Seeds {
    async fn new_tag(&self, owner: UserId) -> Outcome<TagId>;
    async fn names(&self, owner: UserId) -> Outcome<[[muninn_core::Uuid; 2]; 2]>;
    async fn seed(&self, id: EntryId, draft: &Draft<'_>, entry: &Spec) -> Outcome<()>;
}

macro_rules! seeds {
    ($($both:ty),*) => {$(
        impl Seeds for $both {
            async fn new_tag(&self, owner: UserId) -> Outcome<TagId> {
                self.spent.tag(owner).await
            }

            async fn names(&self, owner: UserId) -> Outcome<[[muninn_core::Uuid; 2]; 2]> {
                Ok([
                    [
                        self.spent.named(owner, PLACES[0]).await?,
                        self.spent.named(owner, PLACES[1]).await?,
                    ],
                    [
                        self.earned.named(owner, SOURCES[0]).await?,
                        self.earned.named(owner, SOURCES[1]).await?,
                    ],
                ])
            }

            async fn seed(&self, id: EntryId, draft: &Draft<'_>, entry: &Spec) -> Outcome<()> {
                if entry.kind == ListedKind::Expense {
                    let made = self.spent.add(id, draft).await?;
                    if entry.voided {
                        self.spent.void(&made).await?;
                    }
                } else {
                    let made = self.earned.add(id, draft).await?;
                    if entry.voided {
                        self.earned.void(&made).await?;
                    }
                }
                Ok(())
            }
        }
    )*};
}

seeds!(MemoryBoth, SqliteBoth);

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

fn every_combination() -> Vec<Asked> {
    let first = Asked {
        period: PERIODS[0],
        accounts: &[],
        tags: &[],
        kind: None,
        state: ListedState::Active,
        search: "",
    };
    let mut all = vec![first];
    all = crossed(all, &PERIODS, |asked, period| Asked { period, ..asked });
    all = crossed(all, &SOME, |asked, accounts| Asked { accounts, ..asked });
    all = crossed(all, &SOME, |asked, tags| Asked { tags, ..asked });
    all = crossed(all, &KINDS, |asked, kind| Asked { kind, ..asked });
    all = crossed(all, &STATES, |asked, state| Asked { state, ..asked });
    crossed(all, &SEARCHES, |asked, search| Asked { search, ..asked })
}

fn crossed<V: Copy>(all: Vec<Asked>, values: &[V], set: fn(Asked, V) -> Asked) -> Vec<Asked> {
    all.iter()
        .flat_map(|asked| values.iter().map(|value| set(*asked, *value)))
        .collect()
}

fn fold(text: &str) -> String {
    let spaced = text.split_whitespace().collect::<Vec<_>>().join(" ");
    spaced
        .to_lowercase()
        .replace('é', "e")
        .replace('á', "a")
        .replace('ã', "a")
}

/// Whether the fixture says `entry` meets `asked`.
fn meets(entry: &Spec, asked: &Asked) -> bool {
    let name = match entry.kind {
        ListedKind::Expense => PLACES[entry.name],
        ListedKind::Income => SOURCES[entry.name],
    };
    let wanted = fold(asked.search);
    let text =
        fold(name).contains(&wanted) || entry.note.is_some_and(|note| fold(note).contains(&wanted));
    let state = match asked.state {
        ListedState::Active => !entry.voided,
        ListedState::Voided => entry.voided,
        ListedState::All => true,
    };
    asked.period.0.is_none_or(|first| first <= entry.date)
        && asked.period.1.is_none_or(|last| entry.date <= last)
        && (asked.accounts.is_empty() || asked.accounts.contains(&entry.account))
        && (asked.tags.is_empty() || asked.tags.iter().any(|tag| entry.tags.contains(tag)))
        && asked.kind.is_none_or(|kind| kind == entry.kind)
        && state
        && text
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
    let mut met: Vec<_> = fixture
        .made
        .iter()
        .filter(|(_, entry)| meets(entry, asked))
        .collect();
    met.sort_by_key(|(id, entry)| Reverse((entry.date, *id, entry.kind)));
    met.into_iter().map(|(id, _)| *id).collect()
}

async fn every_filter_and_their_combinations<R, P, S, Q, T, L>(
    both: Both<R, P, S, Q, T, L>,
) -> Outcome<()>
where
    Both<R, P, S, Q, T, L>: Seeds,
    L: EntryListing,
{
    let fixture = fixture(&both).await?;
    for asked in every_combination() {
        let query = EntryQuery::new(fixture.owner, criteria(&fixture, &asked)?);
        let found = both.ids(query).await?;
        ensure!(found == expected(&fixture, &asked), format!("{asked:?}"))?;
    }
    Ok(())
}

async fn an_expense_and_an_income_sharing_an_id_are_both_listed<R, P, S, Q, T, L>(
    both: Both<R, P, S, Q, T, L>,
) -> Outcome<()>
where
    Both<R, P, S, Q, T, L>: Seeds,
    L: EntryListing,
{
    let owner = user();
    let account = both.account(owner);
    let names = both.names(owner).await?;
    let id: EntryId = UuidV7Ids.generate();
    for (kind, entry) in [ListedKind::Expense, ListedKind::Income].iter().zip(0..) {
        let draft = Draft {
            owner,
            account,
            counterparty: names[entry][0],
            date: "2026-02-01",
            tags: Vec::new(),
            note: None,
        };
        both.seed(id, &draft, &spec(*kind, "2026-02-01", 0, 0))
            .await?;
    }
    let query = EntryQuery::new(owner, Criteria::default()).sized(PageSize::new(1).ok_or("size")?);
    let first = both.list.page(query.clone()).await?;
    let cursor = first.next().ok_or("next")?;
    ensure!(cursor.kind() == ListedKind::Income, "income first on a tie")?;
    let rest = both.list.page(query.after(Some(cursor))).await?;
    let kinds: Vec<_> = rest
        .items()
        .iter()
        .map(|one| one.position().kind())
        .collect();
    ensure!(
        kinds == [ListedKind::Expense] && rest.next().is_none(),
        "then the expense"
    )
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
    let both = memory_both();
    run(an_expense_and_an_income_sharing_an_id_are_both_listed(both))
        .unwrap()
        .unwrap();
}

#[test]
fn a_shared_id_lists_twice_on_sqlite() {
    let both = sqlite_both().unwrap();
    run(an_expense_and_an_income_sharing_an_id_are_both_listed(both))
        .unwrap()
        .unwrap();
}
