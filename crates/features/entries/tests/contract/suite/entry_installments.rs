//! Purchases in installments, on both repositories.

use muninn_core::money::{InstallmentCount, InstallmentPlan};
use muninn_entries::adapters::sqlite::SqliteCardCharges;
use muninn_entries::application::{
    AccountFlows, CardCharges, EntryRefusal, EntryRepository, ItemRepository,
};
use muninn_entries::domain::{
    EntryDetails, EntryProfile, EntryState, ExpenseKind, PlaceKind, TagKind,
};

use super::entry_behaviours::edit;
use super::entry_cards_desk::{Carded, Desk, charged, closed, desk_contract};
use super::entry_support::{memory, sqlite_over, store};
use super::support::{Outcome, ensure, run};

/// 1000 in `count` installments on `date`, on the card.
fn split(holder: Carded, count: u16, date: &str) -> Outcome<EntryDetails<ExpenseKind>> {
    let details = charged(holder, 1_000, date)?;
    Ok(in_parts(&details, count)?)
}

fn in_parts(details: &EntryDetails<ExpenseKind>, count: u16) -> Outcome<EntryDetails<ExpenseKind>> {
    let count = InstallmentCount::new(count).ok_or("bad count")?;
    let posting = details
        .posting()
        .in_installments(InstallmentPlan::of(count));
    Ok(EntryDetails::new(posting, details.description().clone()))
}

fn billed(entry: &EntryProfile<ExpenseKind>) -> (i64, Option<u16>) {
    let posting = entry.entry().details().posting();
    let kept = posting.plan().cancelled_after();
    (
        posting.amount().money().minor_units(),
        kept.map(InstallmentCount::get),
    )
}

async fn a_void_with_nothing_closed_voids_every_installment<R, P, T, F, C>(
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
    let details = split(ana, 3, "2026-03-01")?;
    let bought = desk.world.register(ana.person, details).await?;
    ensure!(desk.spent_on(ana).await? == 1_000, "the whole is not used")?;
    let voided = desk.world.entries.void(edit(&bought)).await?;
    ensure!(voided.entry().state() == EntryState::Voided, "not voided")?;
    ensure!(desk.spent_on(ana).await? == 0, "the limit was not freed")
}

async fn a_void_keeps_only_the_installments_on_closed_statements<R, P, T, F, C>(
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
    let details = split(ana, 3, "2026-02-09")?;
    let bought = desk.world.register(ana.person, details).await?;
    let left = desk.world.entries.void(edit(&bought)).await?;
    ensure!(left.entry().state() == EntryState::Active, "voided")?;
    ensure!(billed(&left) == (334, Some(1)), "kept the wrong parts")?;
    let stored = desk.world.entries.get(left.key()).await?;
    ensure!(billed(&stored) == (334, Some(1)), "not stored")?;
    ensure!(desk.spent_on(ana).await? == 334, "the limit was not freed")?;
    let again = desk.world.entries.void(edit(&left)).await;
    ensure!(closed(&again), "voided a closed installment")
}

async fn a_closed_installment_locks_the_money_but_not_the_description<R, P, T, F, C>(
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
    let details = split(ana, 3, "2026-02-09")?;
    let bought = desk.world.register(ana.person, details).await?;
    for attempt in [split(ana, 2, "2026-02-09")?, split(ana, 3, "2026-02-08")?] {
        desk.refuses_to_move(&bought, attempt).await?;
    }
    let left = desk.world.entries.void(edit(&bought)).await?;
    let same = charged(ana, 334, "2026-02-09")?;
    let same = in_parts(&same, 3)?;
    let kept = desk.world.entries.amend(edit(&left), same).await?;
    ensure!(billed(&kept) == (334, Some(1)), "the cancellation was lost")?;
    let other = in_parts(&charged(ana, 1_000, "2026-02-09")?, 3)?;
    desk.refuses_to_move(&kept, other).await
}

async fn an_installment_is_never_zero<R, P, T, F, C>(desk: Desk<R, P, T, F, C>) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
    C: CardCharges,
{
    let ana = desk.holder().await?;
    let tiny = in_parts(&charged(ana, 2, "2026-03-01")?, 3)?;
    let result = desk.world.register(ana.person, tiny).await;
    let refused = matches!(result, Err(EntryRefusal::PartTooSmall));
    ensure!(refused, "a zero installment was taken")
}

desk_contract!(
    a_void_with_nothing_closed_voids_every_installment
    a_void_keeps_only_the_installments_on_closed_statements
    a_closed_installment_locks_the_money_but_not_the_description
    an_installment_is_never_zero
);
