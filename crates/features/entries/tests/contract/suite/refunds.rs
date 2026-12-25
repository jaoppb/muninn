//! What both repositories and the refund use cases must do.

use super::entry_cards_desk::Desk;
use super::entry_support::{sqlite_over, store};
use super::refund_support::{Refunding, amount, key, posted, refund_contract, rule, seen, values};
use super::support::{Outcome, ensure, run};
use muninn_core::calendar::Instant;
use muninn_core::event_store::StreamVersion;
use muninn_core::money::{Currency, InstallmentRefund};
use muninn_entries::adapters::sqlite::{SqliteCardCharges, SqliteExpenses};
use muninn_entries::application::{
    CardCharges, CardQuery, EntryRepository, ItemRepository, RefundKey, RefundProfile,
    RefundRefusal, RefundRepository,
};
use muninn_entries::domain::{EntryProfile, ExpenseKind, PlaceKind, RefundBalance, TagKind};
use muninn_shared::store::read_models::Selection;

async fn a_refund_is_kept_and_lowers_what_was_charged<R, P, T, F, C>(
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
    let found = env.refund(&purchase, values(300, "2026-03-05")?).await?;
    ensure!(env.refunds.get(key(&found)).await? == found, "not stored")?;
    ensure!(found.version() == StreamVersion::FIRST, "version")?;
    ensure!(posted(&found) == "2026-03-05", "posted")?;
    ensure!(env.desk.spent_on(ana).await? == 700, "the sum")
}

async fn a_refund_takes_the_rule_of_the_card_unless_it_says<R, P, T, F, C>(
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
    let card = CardQuery::new(ana.person.owner, ana.card, Currency::BRL);
    env.desk
        .world
        .accounts
        .ruled(card, InstallmentRefund::Spread);
    let purchase = env.bought(ana, "2026-03-01").await?;
    let plain = env.refund(&purchase, values(100, "2026-03-05")?).await?;
    ensure!(rule(&plain) == InstallmentRefund::Spread, "not the card's")?;
    let said = values(100, "2026-03-05")?.ruled(Some(InstallmentRefund::CancelNext));
    let own = env.refund(&purchase, said).await?;
    ensure!(rule(&own) == InstallmentRefund::CancelNext, "not its own")?;
    let plain = env.refunds.get(key(&plain)).await?;
    let restated = env.refunds.amend(seen(&plain), values(150, "2026-03-05")?);
    ensure!(rule(&restated.await?) == InstallmentRefund::Spread, "lost")
}

async fn a_refund_is_amended<R, P, T, F, C>(env: Refunding<R, P, T, F, C>) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: muninn_entries::application::AccountFlows,
    C: CardCharges,
{
    let ana = env.desk.holder().await?;
    let purchase = env.bought(ana, "2026-03-01").await?;
    let first = env.refund(&purchase, values(300, "2026-03-05")?).await?;
    let same = env.refunds.amend(seen(&first), values(300, "2026-03-05")?);
    ensure!(same.await? == first, "identical values changed it")?;
    let changed = env.refunds.amend(seen(&first), values(400, "2026-03-06")?);
    let changed = changed.await?;
    ensure!(amount(&changed) == 400, "not changed")?;
    ensure!(env.desk.spent_on(ana).await? == 600, "amended")?;
    Ok(())
}

async fn a_voided_refund_counts_nowhere<R, P, T, F, C>(env: Refunding<R, P, T, F, C>) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: muninn_entries::application::AccountFlows,
    C: CardCharges,
{
    let ana = env.desk.holder().await?;
    let purchase = env.bought(ana, "2026-03-01").await?;
    let first = env.refund(&purchase, values(400, "2026-03-05")?).await?;
    let voided = env.refunds.void(seen(&first)).await?;
    ensure!(env.desk.spent_on(ana).await? == 1_000, "voided")?;
    let again = env.refunds.void(seen(&voided)).await;
    ensure!(
        matches!(again, Err(RefundRefusal::State(_))),
        "voided twice"
    )
}

async fn a_closed_statement_takes_no_change<R, P, T, F, C>(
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
    let purchase = env.bought(ana, "2026-02-01").await?;
    let old = env.refund(&purchase, values(100, "2026-02-05")?).await?;
    let amended = env.refunds.amend(seen(&old), values(200, "2026-02-05")?);
    ensure!(
        matches!(amended.await, Err(RefundRefusal::StatementClosed)),
        "amended"
    )?;
    let voided = env.refunds.void(seen(&old)).await;
    ensure!(
        matches!(voided, Err(RefundRefusal::StatementClosed)),
        "voided"
    )
}

async fn a_late_refund_goes_on_the_statement_open_today<R, P, T, F, C>(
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
    let purchase = env.bought(ana, "2026-02-01").await?;
    let march = "2026-03-01".parse::<muninn_core::calendar::CalendarDate>()?;
    env.clock.set(Instant::from_unix_millis(1_772_366_400_000));
    let late = env.refund(&purchase, values(100, "2026-02-05")?).await?;
    ensure!(posted(&late) == march.to_string(), "not posted today")?;
    let changed = env.refunds.amend(seen(&late), values(200, "2026-02-05")?);
    ensure!(posted(&changed.await?) == march.to_string(), "moved")
}

refund_contract!(
    a_refund_is_kept_and_lowers_what_was_charged
    a_refund_takes_the_rule_of_the_card_unless_it_says
    a_refund_is_amended
    a_voided_refund_counts_nowhere
    a_closed_statement_takes_no_change
    a_late_refund_goes_on_the_statement_open_today
);

type OnSqlite = Refunding<
    SqliteExpenses,
    muninn_entries::adapters::sqlite::SqlitePlaces,
    muninn_entries::adapters::sqlite::SqliteTags,
    muninn_entries::adapters::sqlite::SqliteFlows,
    SqliteCardCharges,
>;

/// A purchase with one refund that counts and one voided, the former answered.
async fn refunded_twice_voided_once(
    env: &OnSqlite,
    purchase: &EntryProfile<ExpenseKind>,
) -> Outcome<RefundKey> {
    let first = env.refund(purchase, values(100, "2026-03-05")?).await?;
    let gone = env.refund(purchase, values(200, "2026-03-05")?).await?;
    env.refunds.void(seen(&gone)).await?;
    Ok(key(&first))
}

/// A refund and what its purchase answers of it.
#[derive(PartialEq, Eq)]
struct Answered {
    refund: RefundProfile,
    balance: Option<RefundBalance>,
}

async fn answered(
    env: &OnSqlite,
    key: RefundKey,
    purchase: &EntryProfile<ExpenseKind>,
) -> Outcome<Answered> {
    Ok(Answered {
        refund: env.refunds.get(key).await?,
        balance: env.desk.world.entries.refund_balance(purchase).await?,
    })
}

async fn kept_across_a_rebuild(store: muninn_shared::store::Store) -> Outcome<()> {
    let desk = Desk::new(sqlite_over(&store), SqliteCardCharges::new(store.clone()));
    let env = Refunding::new(desk, SqliteExpenses::new(store.clone()));
    let ana = env.desk.holder().await?;
    let purchase = env.bought(ana, "2026-03-01").await?;
    let first = refunded_twice_voided_once(&env, &purchase).await?;
    let before = answered(&env, first, &purchase).await?;
    store.rebuild(&Selection::All).await?;
    let kept = answered(&env, first, &purchase).await? == before;
    let summed = env.desk.spent_on(ana).await? == 900;
    ensure!(kept && summed, "the rebuild changed them")
}

#[test]
fn a_rebuild_keeps_the_refunds() {
    let store = store().unwrap();
    run(kept_across_a_rebuild(store)).unwrap().unwrap();
}
