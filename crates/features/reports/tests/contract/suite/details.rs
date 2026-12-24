//! By card, by method, what left the accounts and the statements due.

use muninn_cards::events::{DueDate, LedgerEvent, PaymentId};
use muninn_core::Uuid;
use muninn_core::money::{InstallmentCount, InstallmentPlan};
use muninn_reports::domain::{Method, MonthReport, Section};
use muninn_shared::store::read_models::Selection;

use super::scene::{Scene, brl, cards, left_by_tag, methods, scene, spent_by_tag};
use super::support::{Outcome, World, both, opening};

/// 300 tagged A and 100 tagged B bought, 200 paid and 200 carried as 240.
async fn carried_once(scene: &Scene) -> Outcome<Uuid> {
    let [first, second, _] = scene.tags;
    scene.buys((300, "2026-03-05"), &[first]).await?;
    scene.buys((100, "2026-03-06"), &[second]).await?;
    scene
        .settles(("2026-03-10", "2026-03-12"), (200, Some((200, 240))))
        .await
}

fn expenses(found: &Section) -> i64 {
    found.totals().expenses().minor_units()
}

fn assert_spent(found: &Section) {
    assert_eq!(
        (expenses(found), cards(found.detail().by_card())),
        (490, vec![440])
    );
    let spent = methods(found.detail().by_method());
    assert_eq!(spent, [(Method::CreditCard, 440), (Method::Pix, 50)]);
}

fn assert_left(found: &Section) {
    let left = found.detail().left();
    let paid = (left.total().minor_units(), cards(left.by_card()));
    assert_eq!(paid, (250, vec![200]));
    let by_method = methods(left.by_method());
    assert_eq!(by_method, [(Method::CreditCard, 200), (Method::Pix, 50)]);
}

async fn both_readings(world: World) -> Outcome<()> {
    let scene = scene(world).await?;
    carried_once(&scene).await?;
    scene.pays_by_pix(50, "2026-03-15").await?;
    let report = scene.march().await?;
    assert_spent(brl(&report)?);
    assert_left(brl(&report)?);
    Ok(())
}

async fn voided(scene: &Scene, payment: Uuid) -> Outcome<MonthReport> {
    let event = LedgerEvent::PaymentVoided(PaymentId::from(payment));
    scene.person.ledger(scene.card, event).await?;
    scene.march().await
}

async fn interest_counts_in_its_tag(world: World) -> Outcome<()> {
    let scene = scene(world).await?;
    let [first, second, juros] = scene.tags;
    let payment = carried_once(&scene).await?;
    let report = scene.march().await?;
    let tags = [first, second, juros].map(|tag| spent_by_tag(brl(&report).ok()?, tag));
    assert_eq!(tags, [Some(300), Some(100), Some(40)]);
    let report = voided(&scene, payment).await?;
    let found = brl(&report)?;
    assert_eq!((expenses(found), spent_by_tag(found, juros)), (400, None));
    Ok(())
}

async fn left_in(scene: &Scene, month: &str) -> Outcome<(Vec<Option<i64>>, [i64; 2])> {
    let report = scene.person.month(month).await?;
    let found = brl(&report)?;
    let tags = scene.tags.map(|tag| left_by_tag(found, tag)).to_vec();
    let total = found.detail().left().total().minor_units();
    Ok((tags, [total, expenses(found)]))
}

async fn a_payment_is_divided_over_the_tags(world: World) -> Outcome<()> {
    let scene = scene(world).await?;
    carried_once(&scene).await?;
    let april = ("2026-04-10", "2026-04-15");
    scene.settles(april, (240, None)).await?;
    let march = left_in(&scene, "2026-03").await?;
    assert_eq!(march, (vec![Some(150), Some(50), None], [200, 440]));
    let april = left_in(&scene, "2026-04").await?;
    assert_eq!(april, (vec![Some(150), Some(50), Some(40)], [240, 0]));
    Ok(())
}

/// Each statement due, as `date total outstanding status`.
fn due(report: &MonthReport) -> Outcome<Vec<String>> {
    let due = brl(report)?.detail().statements_due().iter();
    let rows = due.map(|found| {
        let (dates, owed) = (found.due().dates(), found.due().owed());
        let (total, left) = (owed.total().minor_units(), owed.outstanding().minor_units());
        format!("{} {total} {left} {:?}", dates.due(), found.due().status())
    });
    Ok(rows.collect())
}

async fn due_in(scene: &Scene, month: &str) -> Outcome<Vec<String>> {
    due(&scene.person.month(month).await?)
}

async fn moves_the_due_date(scene: &Scene) -> Outcome<usize> {
    let moved = DueDate::new("2026-03-10".parse()?, "2026-04-02".parse()?);
    let moved = LedgerEvent::DueDateChanged(moved);
    scene.person.ledger(scene.card, moved).await?;
    Ok(due_in(scene, "2026-04").await?.len())
}

async fn due_in_each(scene: &Scene) -> Outcome<Vec<Vec<String>>> {
    let march = due_in(scene, "2026-03").await?;
    let april = due_in(scene, "2026-04").await?;
    Ok(vec![march, april, due_in(scene, "2026-07").await?])
}

async fn statements_fall_due(world: World) -> Outcome<()> {
    let scene = scene(world).await?;
    carried_once(&scene).await?;
    scene.buys((70, "2026-06-12"), &[]).await?;
    let expected = [
        ["2026-03-20 400 0 Paid"],
        ["2026-04-20 240 240 Closed"],
        ["2026-07-20 70 70 Open"],
    ];
    assert_eq!(due_in_each(&scene).await?, expected);
    assert_eq!(moves_the_due_date(&scene).await?, 2);
    Ok(())
}

fn assert_empty(found: &Section) {
    let detail = found.detail();
    assert!(detail.by_card().is_empty() && detail.statements_due().is_empty());
    let left = detail.left().total().minor_units();
    assert_eq!((expenses(found), left), (0, 0));
    assert_eq!(found.by_tag().tags().len(), 0);
}

async fn others_see_nothing(world: World) -> Outcome<()> {
    let scene = scene(world.clone()).await?;
    carried_once(&scene).await?;
    let stranger = world.person();
    let held = opening(1, "BRL", "2026-01-01")?;
    stranger.open("Conta", held).await?;
    let report = stranger.month("2026-03").await?;
    assert_empty(brl(&report)?);
    Ok(())
}

#[test]
fn a_month_reads_as_spent_and_as_left_the_accounts() {
    both(|world| Box::pin(both_readings(world)));
}

#[test]
fn carried_interest_counts_in_the_month_and_the_interest_tag() {
    both(|world| Box::pin(interest_counts_in_its_tag(world)));
}

#[test]
fn a_payment_counts_in_the_tags_of_what_it_paid() {
    both(|world| Box::pin(a_payment_is_divided_over_the_tags(world)));
}

#[test]
fn a_statement_is_listed_in_the_month_it_falls_due() {
    both(|world| Box::pin(statements_fall_due(world)));
}

#[test]
fn another_person_sees_none_of_the_cards() {
    both(|world| Box::pin(others_see_nothing(world)));
}

async fn each_statement_bills_its_part(world: World) -> Outcome<()> {
    let scene = scene(world).await?;
    let count = InstallmentCount::new(3).ok_or("count")?;
    let plan = InstallmentPlan::over(count);
    scene.buys_over((300, "2026-03-05"), plan).await?;
    let expected = [
        ["2026-03-20 100 100 Closed"],
        ["2026-04-20 100 100 Closed"],
        ["2026-05-20 100 100 Closed"],
    ];
    let months = ["2026-03", "2026-04", "2026-05"];
    let mut found = Vec::new();
    for month in months {
        found.push(due_in(&scene, month).await?);
    }
    assert_eq!(found, expected);
    Ok(())
}

async fn rebuilt_the_same(world: World) -> Outcome<()> {
    let scene = scene(world).await?;
    carried_once(&scene).await?;
    let before = scene.march().await?;
    if let World::Sqlite(store) = &scene.person.world {
        store.rebuild(&Selection::All).await?;
    }
    assert_eq!(scene.march().await?, before);
    Ok(())
}

#[test]
fn each_installment_is_on_its_own_statement() {
    both(|world| Box::pin(each_statement_bills_its_part(world)));
}

#[test]
fn a_rebuild_gives_the_same_blocks() {
    both(|world| Box::pin(rebuilt_the_same(world)));
}

async fn an_archived_card_still_falls_due(world: World) -> Outcome<()> {
    let scene = scene(world).await?;
    carried_once(&scene).await?;
    scene.archives_the_card().await?;
    let april = due_in(&scene, "2026-04").await?;
    assert_eq!(april, ["2026-04-20 240 240 Closed"]);
    Ok(())
}

#[test]
fn an_archived_cards_statement_is_still_listed() {
    both(|world| Box::pin(an_archived_card_still_falls_due(world)));
}
