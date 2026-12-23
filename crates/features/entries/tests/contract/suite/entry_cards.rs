//! Expenses charged on a card, on both repositories: what they move and use.

use muninn_core::ids::IdGenerator as _;
use muninn_entries::adapters::sqlite::SqliteCardCharges;
use muninn_entries::application::{AccountFlows, CardCharges, EntryRepository, ItemRepository};
use muninn_entries::domain::{EntryDetails, ExpenseKind, PaymentMethod, PlaceKind, TagKind};
use muninn_shared::ids::UuidV7Ids;

use super::entry_behaviours::edit;
use super::entry_cards_desk::{Carded, Desk, charged, desk_contract, on_account};
use super::entry_support::{Person, memory, sqlite_over, store};
use super::support::{Outcome, ensure, run, user};

async fn a_card_expense_moves_no_account_and_uses_the_card<R, P, T, F, C>(
    desk: Desk<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
    C: CardCharges,
{
    let ana = desk.holder().await?;
    let first = desk
        .world
        .register(ana.person, charged(ana, 1_000, "2026-03-01")?)
        .await?;
    ensure!(desk.world.entries.get(first.key()).await? == first, "read")?;
    ensure!(desk.world.moved(ana.person).await? == 0, "balance moved")?;
    ensure!(desk.spent_on(ana).await? == 1_000, "registered")
}

async fn the_charges_follow_amend_and_void<R, P, T, F, C>(desk: Desk<R, P, T, F, C>) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
    C: CardCharges,
{
    let ana = desk.holder().await?;
    let first = desk.purchase(ana, "2026-03-01").await?;
    let amended = charged(ana, 300, "2099-01-01")?;
    let amended = desk.world.entries.amend(edit(&first), amended).await?;
    ensure!(desk.spent_on(ana).await? == 300, "amended")?;
    desk.world.entries.void(edit(&amended)).await?;
    ensure!(desk.spent_on(ana).await? == 0, "voided")
}

async fn an_amendment_moves_a_purchase_between_account_and_card<R, P, T, F, C>(
    desk: Desk<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
    C: CardCharges,
{
    let ana = desk.holder().await?;
    let first = desk
        .world
        .register(ana.person, on_account(ana, 800, "2026-03-01")?)
        .await?;
    let card = charged(ana, 800, "2026-03-01")?;
    let moved = desk.world.entries.amend(edit(&first), card).await?;
    ensure!(desk.world.moved(ana.person).await? == 0, "still on account")?;
    ensure!(desk.spent_on(ana).await? == 800, "not on card")?;
    let back = on_account(ana, 800, "2026-03-01")?;
    desk.world.entries.amend(edit(&moved), back).await?;
    ensure!(desk.spent_on(ana).await? == 0, "still on card")
}

#[test]
fn a_card_purchase_names_no_method() {
    let holder = Carded {
        person: Person {
            owner: user(),
            account: UuidV7Ids.generate(),
            counterparty: muninn_core::Uuid::nil(),
            tag: UuidV7Ids.generate(),
        },
        card: UuidV7Ids.generate(),
    };
    let details = charged(holder, 10, "2026-03-01").unwrap();
    let description = details.description().clone();
    let paid = description.paid_with(Some(PaymentMethod::Pix)).unwrap();
    let both = EntryDetails::new(*details.posting(), paid);
    assert!(both.consistent().is_err());
    assert!(details.consistent().is_ok());
}

desk_contract!(
    a_card_expense_moves_no_account_and_uses_the_card
    the_charges_follow_amend_and_void
    an_amendment_moves_a_purchase_between_account_and_card
);
