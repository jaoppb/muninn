//! Paging by cursor: no entry is repeated or skipped, whatever is added between pages.

use muninn_core::Uuid;
use muninn_core::ids::UserId;
use muninn_entries::application::{Criteria, EntryPosition, EntryQuery, PageSize};
use muninn_entries::domain::{AccountId, EntryId};

use super::entry_list_both::{memory_both, sqlite_both};
use super::entry_list_support::{Draft, Ledger, ids_of};
use super::support::{Outcome, ensure, run, user};

/// Several on one day, so the id breaks the tie.
const DATES: [&str; 5] = [
    "2026-01-10",
    "2026-02-10",
    "2026-02-10",
    "2026-02-10",
    "2026-03-10",
];

/// The person adding expenses.
struct Adding {
    owner: UserId,
    account: AccountId,
    place: Uuid,
}

async fn adding<L: Ledger>(ledger: &L) -> Outcome<Adding> {
    let owner = user();
    let account = ledger.account(owner);
    let draft = Draft::new(owner, account, DATES[0]);
    Ok(Adding {
        owner,
        account,
        place: ledger.named(&draft, "Feira").await?,
    })
}

async fn add<L: Ledger>(ledger: &L, who: &Adding, date: &'static str) -> Outcome<EntryId> {
    let draft = Draft::new(who.owner, who.account, date).pointing_at(who.place);
    ledger.add(&draft).await?;
    Ok(draft.entry_id)
}

/// The five entries, in the order of the list.
async fn five<L: Ledger>(ledger: &L, who: &Adding) -> Outcome<Vec<EntryId>> {
    let mut made = Vec::new();
    for date in DATES {
        made.push((date, add(ledger, who, date).await?));
    }
    made.sort_by(|left, right| right.cmp(left));
    Ok(made.into_iter().map(|(_, entry_id)| entry_id).collect())
}

/// The pages of two after `cursor`, joined.
async fn walk<L: Ledger>(
    ledger: &L,
    query: EntryQuery,
    cursor: Option<EntryPosition>,
) -> Outcome<Vec<EntryId>> {
    let mut page = ledger.page(query.clone().after(cursor)).await?;
    let mut seen = ids_of(&page);
    while let Some(next) = page.next() {
        page = ledger.page(query.clone().after(Some(next))).await?;
        seen.extend(ids_of(&page));
    }
    ensure!(page.items().len() <= 2, "a page holds two")?;
    Ok(seen)
}

fn pages_of_two(owner: UserId) -> Outcome<EntryQuery> {
    let two = PageSize::new(2).ok_or("size")?;
    Ok(EntryQuery::new(owner, Criteria::default()).sized(two))
}

/// Adds one newer than the cursor, one on its day, one in the middle and one older; answers the
/// last two, which the pages still to come must show.
async fn add_between<L: Ledger>(ledger: &L, who: &Adding) -> Outcome<[EntryId; 2]> {
    add(ledger, who, "2026-04-01").await?;
    add(ledger, who, "2026-02-10").await?;
    let middle = add(ledger, who, "2026-02-01").await?;
    let oldest = add(ledger, who, "2025-12-01").await?;
    Ok([middle, oldest])
}

async fn inserts_do_not_disturb_paging<L: Ledger>(ledger: L) -> Outcome<()> {
    let who = adding(&ledger).await?;
    let mut expected = five(&ledger, &who).await?;
    let query = pages_of_two(who.owner)?;
    let all = walk(&ledger, query.clone(), None).await?;
    ensure!(all == expected, "no gap, no repeat")?;
    let first = ledger.page(query.clone()).await?;
    let mut seen = ids_of(&first);
    let [middle, oldest] = add_between(&ledger, &who).await?;
    seen.extend(walk(&ledger, query, first.next()).await?);
    expected.insert(4, middle);
    expected.push(oldest);
    ensure!(seen == expected, "inserts do not disturb the rest")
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
