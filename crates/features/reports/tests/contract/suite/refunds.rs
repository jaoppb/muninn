//! Refunds of card purchases in the month view: the purchase's month is corrected, and the
//! statements and the charges due follow the card's rules.

use muninn_core::money::InstallmentRefund;
use muninn_entries::events::RefundEvent;
use muninn_reports::domain::{MonthReport, Section};

use super::scene::{Scene, brl, cards, refunded, scene, spent_by_tag};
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
    let (entry, _) = scene.bought((300, "2026-03-05"), &[tag], 1).await?;
    scene
        .refund(entry, (100, "2026-04-05"), InstallmentRefund::Credit)
        .await?;
    let report = section_of(&scene, "2026-03").await?;
    let march = brl(&report)?;
    assert_eq!(spent(march), 200);
    assert_eq!(spent_by_tag(march, tag), Some(200));
    assert_eq!(cards(march.detail().by_card()), [200]);
    let april = section_of(&scene, "2026-04").await?;
    assert_eq!(spent(brl(&april)?), 0);
    Ok(())
}

async fn an_amended_or_voided_refund_is_taken_back(world: World) -> Outcome<()> {
    let scene = scene(world).await?;
    let (entry, details) = scene.bought((300, "2026-03-05"), &[], 1).await?;
    let rule = InstallmentRefund::Credit;
    let refund = scene.refund(entry, (100, "2026-03-06"), rule).await?;
    let amended = refunded((250, "2026-03-06"), rule)?;
    scene
        .refunds(entry, RefundEvent::Amended(refund, amended))
        .await?;
    // Amending the purchase keeps its refunds.
    scene.amends(entry, details).await?;
    let report = section_of(&scene, "2026-03").await?;
    assert_eq!(spent(brl(&report)?), 50);
    scene.refunds(entry, RefundEvent::Voided(refund)).await?;
    let report = section_of(&scene, "2026-03").await?;
    assert_eq!(spent(brl(&report)?), 300);
    Ok(())
}

async fn a_wholly_refunded_purchase_charges_no_card(world: World) -> Outcome<()> {
    let scene = scene(world).await?;
    let (entry, _) = scene.bought((300, "2026-03-05"), &[], 1).await?;
    scene
        .refund(entry, (300, "2026-03-06"), InstallmentRefund::Credit)
        .await?;
    let report = section_of(&scene, "2026-03").await?;
    let march = brl(&report)?;
    assert_eq!(spent(march), 0);
    assert!(march.detail().by_card().is_empty());
    assert!(statements(march).is_empty());
    Ok(())
}

async fn cancelled_installments_leave_the_charges_due(world: World) -> Outcome<()> {
    let scene = scene(world).await?;
    let (entry, _) = scene.bought((900, "2026-03-05"), &[], 3).await?;
    scene
        .refund(entry, (400, "2026-03-15"), InstallmentRefund::CancelLast)
        .await?;
    for (month, expected) in [("2026-03", 300), ("2026-04", 200), ("2026-05", 0)] {
        let report = section_of(&scene, month).await?;
        let found = brl(&report)?;
        assert_eq!(due(found), expected, "{month}");
        let listed = (expected > 0).then_some(expected);
        assert_eq!(statements(found), Vec::from_iter(listed), "{month}");
    }
    Ok(())
}

async fn a_negative_statement_passes_its_credit_to_the_next(world: World) -> Outcome<()> {
    let scene = scene(world).await?;
    let (entry, _) = scene.bought((1_000, "2026-01-05"), &[], 1).await?;
    scene
        .refund(entry, (1_000, "2026-01-15"), InstallmentRefund::Credit)
        .await?;
    scene.bought((300, "2026-03-05"), &[], 1).await?;
    scene.bought((900, "2026-03-15"), &[], 1).await?;
    let report = section_of(&scene, "2026-02").await?;
    assert!(statements(brl(&report)?).is_empty());
    let report = section_of(&scene, "2026-03").await?;
    assert!(statements(brl(&report)?).is_empty());
    let report = section_of(&scene, "2026-04").await?;
    assert_eq!(statements(brl(&report)?), [200]);
    Ok(())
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
