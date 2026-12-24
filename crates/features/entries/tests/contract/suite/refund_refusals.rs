//! What the refund use cases, and a refunded purchase, refuse.

use super::entry_behaviours::edit;
use super::entry_cards_desk::{charged, on_account};
use super::refund_support::{Refunding, refund_contract, request, seen, values, why};
use super::support::{Outcome, ensure};
use muninn_core::ids::IdGenerator as _;
use muninn_core::money::Money;
use muninn_entries::application::{
    CardCharges, EntryRefusal, EntryRepository, ItemRepository, RefundDraft, RefundRepository,
    RefundValues,
};
use muninn_entries::domain::{Amount, EntryId, EntryProfile, ExpenseKind, PlaceKind, TagKind};
use muninn_shared::ids::UuidV7Ids;

async fn refunds_come_to_at_most_what_was_bought<R, P, T, F, C>(
    env: Refunding<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: muninn_entries::application::AccountFlows,
    C: CardCharges,
{
    let ana = env.desk.holder().await?;
    let purchase = env.bought(ana, "2026-03-01").await?;
    env.refund(&purchase, values(600, "2026-03-05")?).await?;
    let over = env.refund(&purchase, values(401, "2026-03-05")?).await;
    let rest = env.refund(&purchase, values(400, "2026-03-05")?).await?;
    let grown = env.refunds.amend(seen(&rest), values(401, "2026-03-05")?);
    let found = [why(&over), why(&grown.await)];
    ensure!(found == ["exceeds"; 2], "another refusal")
}

async fn a_voided_refund_leaves_room_for_another<R, P, T, F, C>(
    env: Refunding<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: muninn_entries::application::AccountFlows,
    C: CardCharges,
{
    let ana = env.desk.holder().await?;
    let purchase = env.bought(ana, "2026-03-01").await?;
    let first = env.refund(&purchase, values(600, "2026-03-05")?).await?;
    env.refunds.void(seen(&first)).await?;
    env.refund(&purchase, values(1_000, "2026-03-05")?).await?;
    ensure!(env.desk.spent_on(ana).await? == 0, "all of it")
}

async fn only_a_live_card_purchase_is_refunded<R, P, T, F, C>(
    env: Refunding<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: muninn_entries::application::AccountFlows,
    C: CardCharges,
{
    let ana = env.desk.holder().await?;
    let purchase = env.bought(ana, "2026-03-01").await?;
    let early = env.refund(&purchase, values(1, "2026-02-28")?).await;
    let dollars = Amount::new(Money::new(1, "USD".parse()?))?;
    let foreign = RefundValues::new(dollars, "2026-03-05".parse()?);
    let foreign = env.refund(&purchase, foreign).await;
    let found = [why(&early), why(&foreign)];
    ensure!(found == ["before", "currency"], "another refusal")
}

async fn nothing_but_a_live_card_purchase_is_refunded<R, P, T, F, C>(
    env: Refunding<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: muninn_entries::application::AccountFlows,
    C: CardCharges,
{
    let ana = env.desk.holder().await?;
    let purchase = env.bought(ana, "2026-03-01").await?;
    let cash = on_account(ana, 100, "2026-03-01")?;
    let cash = env.desk.world.register(ana.person, cash).await?;
    let cash = env.refund(&cash, values(1, "2026-03-05")?).await;
    let gone = env.desk.world.entries.void(edit(&purchase)).await?;
    let gone = env.refund(&gone, values(1, "2026-03-05")?).await;
    let asked = request(ana.person.owner, UuidV7Ids.generate());
    let nothing: EntryId = UuidV7Ids.generate();
    let draft = RefundDraft::new(nothing, values(1, "2026-03-05")?);
    let missing = env.refunds.register(asked, draft).await;
    let found = [why(&cash), why(&gone), why(&missing)];
    ensure!(found == ["account", "voided", "missing"], "another refusal")
}

async fn a_used_id_and_a_stale_version_are_refused<R, P, T, F, C>(
    env: Refunding<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: muninn_entries::application::AccountFlows,
    C: CardCharges,
{
    let ana = env.desk.holder().await?;
    let purchase = env.bought(ana, "2026-03-01").await?;
    let first = env.refund(&purchase, values(100, "2026-03-05")?).await?;
    let used = first.refund().registration().refund_id();
    let draft = RefundDraft::new(purchase.key().entry_id(), values(100, "2026-03-05")?);
    let again = env.refunds.register(request(ana.person.owner, used), draft);
    let again = again.await;
    env.refund(&purchase, values(100, "2026-03-05")?).await?;
    let stale = env.refunds.void(seen(&first)).await;
    let found = [why(&again), why(&stale)];
    ensure!(found == ["taken", "stale"], "another refusal")
}

async fn a_refunded_purchase_keeps_what_the_refund_needs<R, P, T, F, C>(
    env: Refunding<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: muninn_entries::application::AccountFlows,
    C: CardCharges,
{
    let ana = env.desk.holder().await?;
    let purchase = env.bought(ana, "2026-03-01").await?;
    env.refund(&purchase, values(400, "2026-03-05")?).await?;
    let entries = &env.desk.world.entries;
    let voided = entries.void(edit(&purchase)).await;
    let lower = entries.amend(edit(&purchase), charged(ana, 399, "2026-03-01")?);
    let later = charged(ana, 1_000, "2026-03-06")?;
    let later = entries.amend(edit(&purchase), later);
    let moved = on_account(ana, 1_000, "2026-03-01")?;
    let moved = entries.amend(edit(&purchase), moved);
    let found = [voided, lower.await, later.await, moved.await];
    ensure!(found.iter().all(refused), "a change went through")
}

async fn a_change_the_refund_allows_goes_through<R, P, T, F, C>(
    env: Refunding<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: muninn_entries::application::AccountFlows,
    C: CardCharges,
{
    let ana = env.desk.holder().await?;
    let purchase = env.bought(ana, "2026-03-01").await?;
    let refund = env.refund(&purchase, values(400, "2026-03-05")?).await?;
    let entries = &env.desk.world.entries;
    let allowed = charged(ana, 400, "2026-03-05")?;
    let amended = entries.amend(edit(&purchase), allowed).await?;
    env.refunds.void(seen(&refund)).await?;
    entries.void(edit(&amended)).await?;
    Ok(())
}

fn refused(result: &Result<EntryProfile<ExpenseKind>, EntryRefusal>) -> bool {
    matches!(result, Err(EntryRefusal::Refunded))
}

refund_contract!(
    refunds_come_to_at_most_what_was_bought
    a_voided_refund_leaves_room_for_another
    only_a_live_card_purchase_is_refunded
    nothing_but_a_live_card_purchase_is_refunded
    a_used_id_and_a_stale_version_are_refused
    a_refunded_purchase_keeps_what_the_refund_needs
    a_change_the_refund_allows_goes_through
);
