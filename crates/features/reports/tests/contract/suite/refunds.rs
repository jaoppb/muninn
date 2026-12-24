//! Refunds of card purchases in the month view: the purchase's month is corrected, and the
//! statements and the charges due follow the card's rules.

use muninn_core::Uuid;
use muninn_core::money::InstallmentRefund;
use muninn_entries::events::{RefundEvent, RefundId};
use muninn_reports::domain::{MonthReport, Section};

use super::scene::{Scene, brl, cards, left_by_tag, scene, spent_by_tag};
use super::scene_refunds::refunded;
use super::support::{Outcome, World, both};

async fn section_of(scene: &Scene, month: &str) -> Outcome<MonthReport> {
    scene.person.month(month).await
}

fn spent(found: &Section) -> i64 {
    found.totals().expenses().minor_units()
}

/// What the card charges are due in the month.
fn due(found: &Section) -> i64 {
    found.due().total().minor_units()
}

/// The totals of the statements due in the month.
fn statements(found: &Section) -> Vec<i64> {
    let due = found.detail().statements_due().iter();
    due.map(|found| found.due().owed().total().minor_units())
        .collect()
}

async fn a_refund_corrects_the_month_of_the_purchase(world: World) -> Outcome<()> {
    let scene = scene(world).await?;
    let tag = scene.tags[0];
    let (entry, _) = scene.bought((300, "2026-03-05", 1), &[tag]).await?;
    scene
        .refund(entry, (100, "2026-04-05", InstallmentRefund::Credit))
        .await?;
    let report = section_of(&scene, "2026-03").await?;
    let march = brl(&report)?;
    let april = section_of(&scene, "2026-04").await?;
    let found = (spent(march), spent_by_tag(march, tag), spent(brl(&april)?));
    assert_eq!(found, (200, Some(200), 0));
    assert_eq!(cards(march.detail().by_card()), [200]);
    Ok(())
}

async fn an_amended_or_voided_refund_is_taken_back(world: World) -> Outcome<()> {
    let scene = scene(world).await?;
    let (entry, details) = scene.bought((300, "2026-03-05", 1), &[]).await?;
    let refund = refunded_then_amended(&scene, entry).await?;
    // Amending the purchase keeps its refunds.
    scene.amends(entry, details).await?;
    let found = before_and_after_voiding(&scene, entry, refund).await?;
    assert_eq!(found, (50, 300));
    Ok(())
}

/// A refund of 100 amended to 250.
async fn refunded_then_amended(scene: &Scene, entry: Uuid) -> Outcome<RefundId> {
    let rule = InstallmentRefund::Credit;
    let refund = scene.refund(entry, (100, "2026-03-06", rule)).await?;
    let amended = refunded((250, "2026-03-06"), rule)?;
    scene
        .refunds(entry, RefundEvent::Amended(refund, amended))
        .await?;
    Ok(refund)
}

/// What March spent with the refund, and once it is voided.
async fn before_and_after_voiding(
    scene: &Scene,
    entry: Uuid,
    refund: RefundId,
) -> Outcome<(i64, i64)> {
    let before = spent_in_march(scene).await?;
    scene.refunds(entry, RefundEvent::Voided(refund)).await?;
    Ok((before, spent_in_march(scene).await?))
}

async fn spent_in_march(scene: &Scene) -> Outcome<i64> {
    let report = section_of(scene, "2026-03").await?;
    Ok(spent(brl(&report)?))
}

async fn a_wholly_refunded_purchase_charges_no_card(world: World) -> Outcome<()> {
    let scene = scene(world).await?;
    let (entry, _) = scene.bought((300, "2026-03-05", 1), &[]).await?;
    scene
        .refund(entry, (300, "2026-03-06", InstallmentRefund::Credit))
        .await?;
    let report = section_of(&scene, "2026-03").await?;
    let march = brl(&report)?;
    let carded = cards(march.detail().by_card());
    let found = (spent(march), carded, statements(march));
    assert_eq!(found, (0, Vec::new(), Vec::new()));
    Ok(())
}

/// The totals of the statements due in each month.
async fn totals_due(scene: &Scene, months: [&str; 3]) -> Outcome<Vec<Vec<i64>>> {
    let mut found = Vec::new();
    for month in months {
        found.push(owed_in(scene, month).await?.1);
    }
    Ok(found)
}

/// What the card charges and the statements total in the month.
async fn owed_in(scene: &Scene, month: &str) -> Outcome<(i64, Vec<i64>)> {
    let report = section_of(scene, month).await?;
    let found = brl(&report)?;
    Ok((due(found), statements(found)))
}

async fn cancelled_installments_leave_the_charges_due(world: World) -> Outcome<()> {
    let scene = scene(world).await?;
    let (entry, _) = scene.bought((900, "2026-03-05", 3), &[]).await?;
    let rule = InstallmentRefund::CancelLast;
    scene.refund(entry, (400, "2026-03-15", rule)).await?;
    let found = [
        owed_in(&scene, "2026-03").await?,
        owed_in(&scene, "2026-04").await?,
        owed_in(&scene, "2026-05").await?,
    ];
    assert_eq!(found, [(300, vec![300]), (200, vec![200]), (0, vec![])]);
    Ok(())
}

async fn a_negative_statement_passes_its_credit_to_the_next(world: World) -> Outcome<()> {
    let scene = scene(world).await?;
    let (entry, _) = scene.bought((1_000, "2026-01-05", 1), &[]).await?;
    scene
        .refund(entry, (1_000, "2026-01-15", InstallmentRefund::Credit))
        .await?;
    scene.bought((300, "2026-03-05", 1), &[]).await?;
    scene.bought((900, "2026-03-15", 1), &[]).await?;
    let months = ["2026-02", "2026-03", "2026-04"];
    let found = totals_due(&scene, months).await?;
    assert_eq!(found, [vec![], vec![], vec![200]]);
    Ok(())
}

/// What left the accounts by each of the first two tags, paying a statement that holds a
/// purchase of each, the first wholly refunded.
async fn left_after_paying(scene: &Scene) -> Outcome<[Option<i64>; 2]> {
    let [first, second, _] = scene.tags;
    let (entry, _) = scene.bought((100, "2026-03-05", 1), &[first]).await?;
    scene.bought((100, "2026-03-06", 1), &[second]).await?;
    scene
        .refund(entry, (100, "2026-03-07", InstallmentRefund::Credit))
        .await?;
    let dates = ("2026-03-10", "2026-03-12");
    scene.settles(dates, (100, None)).await?;
    let report = section_of(scene, "2026-03").await?;
    let march = brl(&report)?;
    Ok([first, second].map(|tag| left_by_tag(march, tag)))
}

async fn a_payment_counts_no_refunded_purchase(world: World) -> Outcome<()> {
    let scene = scene(world).await?;
    assert_eq!(left_after_paying(&scene).await?, [None, Some(100)]);
    Ok(())
}

#[test]
fn a_statement_payment_is_not_divided_over_what_was_refunded() {
    both(|world| Box::pin(a_payment_counts_no_refunded_purchase(world)));
}

#[test]
fn a_refund_corrects_the_month_of_the_purchase_it_refunds() {
    both(|world| Box::pin(a_refund_corrects_the_month_of_the_purchase(world)));
}

#[test]
fn an_amended_or_voided_refund_is_taken_back_from_the_month() {
    both(|world| Box::pin(an_amended_or_voided_refund_is_taken_back(world)));
}

#[test]
fn a_purchase_refunded_in_full_charges_no_card() {
    both(|world| Box::pin(a_wholly_refunded_purchase_charges_no_card(world)));
}

#[test]
fn installments_a_refund_cancels_leave_the_charges_due() {
    both(|world| Box::pin(cancelled_installments_leave_the_charges_due(world)));
}

#[test]
fn a_negative_statement_passes_its_credit_to_the_next_one() {
    both(|world| Box::pin(a_negative_statement_passes_its_credit_to_the_next(world)));
}
