//! What was refunded of a purchase and what is left, one at a time and a page at once.

use muninn_entries::adapters::memory_entries::{MemoryExpenses, MemoryIncomes};
use muninn_entries::adapters::memory_listing::MemoryListing;
use muninn_entries::adapters::sqlite::{SqliteCardCharges, SqliteExpenses, SqliteListing};
use muninn_entries::application::{
    AccountFlows, CardCharges, Criteria, EntryList, EntryListing, EntryQuery, EntryRepository,
    ItemRepository, ListedEntry, ListedState, Purchases, RefundRepository, Selection,
};
use muninn_entries::domain::{EntryProfile, ExpenseKind, PlaceKind, RefundBalance, TagKind};

use super::entry_accounts::Accounts;
use super::entry_behaviours::edit;
use super::entry_cards_desk::{Carded, Desk, on_account};
use super::entry_support::{memory, sqlite_over, store};
use super::refund_support::{Refunding, seen, values};
use super::support::{Outcome, ensure, run, user};

fn sums(found: Option<RefundBalance>) -> Option<(i64, i64)> {
    let balance = found?;
    let refunded = balance.refunded().minor_units();
    Some((refunded, balance.refundable().minor_units()))
}

/// The desk and the list over the same expenses.
struct Both<R, P, T, F, C, L> {
    env: Refunding<R, P, T, F, C>,
    list: EntryList<L, Accounts>,
}

impl<R, P, T, F, C, L> Both<R, P, T, F, C, L>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
    C: CardCharges,
    L: EntryListing,
{
    /// What the single answer says, checked against what the page says of the same entry.
    async fn balance(&self, entry: &EntryProfile<ExpenseKind>) -> Outcome<Option<(i64, i64)>> {
        let key = entry.key();
        let found = self.env.desk.world.entries.get(key).await?;
        let single = self.env.desk.world.entries.refund_balance(&found).await?;
        let query = EntryQuery::new(
            key.owner(),
            Criteria::new(Selection::new(None, ListedState::All)),
        );
        let page = self.list.page(query).await?;
        let refunds = self.list.refunds(key.owner(), &page).await?;
        let listed = page.items().iter().find_map(|item| match item {
            ListedEntry::Expense(listed) if listed.key() == key => Some(refunds.balance(listed)),
            _ => None,
        });
        ensure!(listed == Some(single), "the page says something else")?;
        Ok(sums(single))
    }
}

async fn it_follows_every_refund_registered<R, P, T, F, C, L>(
    both: Both<R, P, T, F, C, L>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
    C: CardCharges,
    L: EntryListing,
{
    let ana = both.env.desk.holder().await?;
    let purchase = both.env.bought(ana, "2026-03-01").await?;
    ensure!(both.balance(&purchase).await? == Some((0, 1_000)), "new")?;
    both.env
        .refund(&purchase, values(300, "2026-03-05")?)
        .await?;
    ensure!(both.balance(&purchase).await? == Some((300, 700)), "one")?;
    both.env
        .refund(&purchase, values(100, "2026-03-05")?)
        .await?;
    ensure!(both.balance(&purchase).await? == Some((400, 600)), "two")
}

async fn it_follows_an_amendment_and_a_void<R, P, T, F, C, L>(
    both: Both<R, P, T, F, C, L>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
    C: CardCharges,
    L: EntryListing,
{
    let ana = both.env.desk.holder().await?;
    let purchase = both.env.bought(ana, "2026-03-01").await?;
    let value = values(300, "2026-03-05")?;
    let first = both.env.refund(&purchase, value).await?;
    let restated = values(500, "2026-03-05")?;
    let changed = both.env.refunds.amend(seen(&first), restated).await?;
    ensure!(
        both.balance(&purchase).await? == Some((500, 500)),
        "amended"
    )?;
    both.env.refunds.void(seen(&changed)).await?;
    ensure!(both.balance(&purchase).await? == Some((0, 1_000)), "voided")
}

async fn an_account_expense_has_none_and_a_voided_purchase_has_nothing_left<R, P, T, F, C, L>(
    both: Both<R, P, T, F, C, L>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
    C: CardCharges,
    L: EntryListing,
{
    let ana: Carded = both.env.desk.holder().await?;
    let details = on_account(ana, 1_000, "2026-03-01")?;
    let paid = both.env.desk.world.register(ana.person, details).await?;
    ensure!(both.balance(&paid).await?.is_none(), "an account expense")?;
    let purchase = both.env.bought(ana, "2026-03-01").await?;
    both.env.desk.world.entries.void(edit(&purchase)).await?;
    ensure!(both.balance(&purchase).await? == Some((0, 0)), "voided")
}

async fn a_page_holds_nothing_of_anothers_refunds<R, P, T, F, C, L>(
    env: Refunding<R, P, T, F, C>,
    listing: L,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
    C: CardCharges,
    L: EntryListing,
{
    let ana = env.desk.holder().await?;
    let purchase = env.bought(ana, "2026-03-01").await?;
    env.refund(&purchase, values(300, "2026-03-05")?).await?;
    let asked = Purchases::new(user(), vec![purchase.key().entry_id()]);
    let found = listing.refunds(asked).await?;
    ensure!(
        sums(found.balance(&purchase)) == Some((0, 1_000)),
        "another's"
    )
}

macro_rules! in_memory {
    ($env:ident, $listing:ident, $body:expr) => {{
        let world = memory();
        let expenses: MemoryExpenses = world.flows.clone();
        let $listing = MemoryListing::new(expenses.clone(), MemoryIncomes::default());
        let $env = Refunding::new(Desk::new(world, expenses.clone()), expenses);
        run($body).unwrap().unwrap();
    }};
}

macro_rules! on_sqlite {
    ($env:ident, $listing:ident, $body:expr) => {{
        let store = store().unwrap();
        let $listing = SqliteListing::new(store.clone());
        let desk = Desk::new(sqlite_over(&store), SqliteCardCharges::new(store.clone()));
        let $env = Refunding::new(desk, SqliteExpenses::new(store));
        run($body).unwrap().unwrap();
    }};
}

fn both<R, P, T, F, C, L>(env: Refunding<R, P, T, F, C>, listing: L) -> Both<R, P, T, F, C, L>
where
    L: EntryListing,
{
    let list = EntryList::new(listing, env.desk.world.accounts.clone());
    Both { env, list }
}

#[test]
fn the_balance_follows_each_refund_in_memory() {
    in_memory!(
        env,
        listing,
        it_follows_every_refund_registered(both(env, listing))
    );
}

#[test]
fn the_balance_follows_each_refund_on_sqlite() {
    on_sqlite!(
        env,
        listing,
        it_follows_every_refund_registered(both(env, listing))
    );
}

#[test]
fn the_balance_follows_an_amendment_and_a_void_in_memory() {
    in_memory!(
        env,
        listing,
        it_follows_an_amendment_and_a_void(both(env, listing))
    );
}

#[test]
fn the_balance_follows_an_amendment_and_a_void_on_sqlite() {
    on_sqlite!(
        env,
        listing,
        it_follows_an_amendment_and_a_void(both(env, listing))
    );
}

#[test]
fn an_account_expense_has_no_balance_in_memory() {
    in_memory!(
        env,
        listing,
        an_account_expense_has_none_and_a_voided_purchase_has_nothing_left(both(env, listing))
    );
}

#[test]
fn an_account_expense_has_no_balance_on_sqlite() {
    on_sqlite!(
        env,
        listing,
        an_account_expense_has_none_and_a_voided_purchase_has_nothing_left(both(env, listing))
    );
}

#[test]
fn a_page_holds_nothing_of_anothers_refunds_in_memory() {
    in_memory!(
        env,
        listing,
        a_page_holds_nothing_of_anothers_refunds(env, listing)
    );
}

#[test]
fn a_page_holds_nothing_of_anothers_refunds_on_sqlite() {
    on_sqlite!(
        env,
        listing,
        a_page_holds_nothing_of_anothers_refunds(env, listing)
    );
}
