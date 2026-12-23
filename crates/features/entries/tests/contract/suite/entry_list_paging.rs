//! Paging by cursor: no entry is repeated or skipped, whatever is added between pages.

use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_entries::application::{Criteria, EntryListing, EntryPosition, EntryQuery, PageSize};
use muninn_entries::domain::{AccountId, EntryId, ExpenseKind, PlaceKind};
use muninn_shared::ids::UuidV7Ids;

use super::entry_list_support::{Both, Draft, memory_both, sqlite_both};
use super::support::{Outcome, ensure, run, user};

/// The person adding expenses.
struct Adding {
    owner: UserId,
    account: AccountId,
    place: muninn_core::Uuid,
}

async fn add<R, P, S, Q, T, L>(
    both: &Both<R, P, S, Q, T, L>,
    who: &Adding,
    date: &str,
) -> Outcome<EntryId>
where
    R: muninn_entries::application::EntryRepository<Kind = ExpenseKind>,
    P: muninn_entries::application::ItemRepository<Kind = PlaceKind>,
    T: muninn_entries::application::ItemRepository<Kind = muninn_entries::domain::TagKind>,
    L: EntryListing,
{
    let draft = Draft {
        owner: who.owner,
        account: who.account,
        counterparty: who.place,
        date,
        tags: Vec::new(),
        note: None,
    };
    let id: EntryId = UuidV7Ids.generate();
    both.spent.add(id, &draft).await?;
    Ok(id)
}

/// The pages of two after `cursor`, joined.
async fn walk<R, P, S, Q, T, L: EntryListing>(
    both: &Both<R, P, S, Q, T, L>,
    query: EntryQuery,
    mut cursor: Option<EntryPosition>,
) -> Outcome<Vec<EntryId>> {
    let mut seen = Vec::new();
    loop {
        let page = both.list.page(query.clone().after(cursor)).await?;
        ensure!(page.items().len() <= 2, "a page holds two")?;
        seen.extend(page.items().iter().map(super::entry_list_support::id_of));
        cursor = page.next();
        if cursor.is_none() {
            return Ok(seen);
        }
    }
}

async fn inserts_do_not_disturb_paging<R, P, S, Q, T, L>(
    both: Both<R, P, S, Q, T, L>,
) -> Outcome<()>
where
    R: muninn_entries::application::EntryRepository<Kind = ExpenseKind>,
    P: muninn_entries::application::ItemRepository<Kind = PlaceKind>,
    T: muninn_entries::application::ItemRepository<Kind = muninn_entries::domain::TagKind>,
    L: EntryListing,
{
    let owner = user();
    let who = Adding {
        owner,
        account: both.account(owner),
        place: both.spent.named(owner, "Feira").await?,
    };
    // Several on one day, so the id breaks the tie.
    let mut old = Vec::new();
    for date in [
        "2026-01-10",
        "2026-02-10",
        "2026-02-10",
        "2026-02-10",
        "2026-03-10",
    ] {
        old.push((date, add(&both, &who, date).await?));
    }
    let two = PageSize::new(2).ok_or("size")?;
    let query = EntryQuery::new(owner, Criteria::default()).sized(two);
    let mut expected = old.clone();
    expected.sort_by(|left, right| right.cmp(left));
    let expected: Vec<_> = expected.into_iter().map(|(_, id)| id).collect();
    ensure!(
        walk(&both, query.clone(), None).await? == expected,
        "no gap, no repeat"
    )?;

    let first = both.list.page(query.clone()).await?;
    let mut seen: Vec<_> = first
        .items()
        .iter()
        .map(super::entry_list_support::id_of)
        .collect();
    // Newer than the cursor, on the cursor's day, in the middle and older.
    add(&both, &who, "2026-04-01").await?;
    add(&both, &who, "2026-02-10").await?;
    let middle = add(&both, &who, "2026-02-01").await?;
    let oldest = add(&both, &who, "2025-12-01").await?;
    seen.extend(walk(&both, query, first.next()).await?);
    let mut wanted = expected.clone();
    wanted.insert(4, middle);
    wanted.push(oldest);
    ensure!(seen == wanted, "inserts do not disturb the rest")
}

#[test]
fn paging_is_stable_in_memory() {
    run(inserts_do_not_disturb_paging(memory_both()))
        .unwrap()
        .unwrap();
}

#[test]
fn paging_is_stable_on_sqlite() {
    let both = sqlite_both().unwrap();
    run(inserts_do_not_disturb_paging(both)).unwrap().unwrap();
}
