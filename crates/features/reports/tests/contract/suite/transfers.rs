//! Transfers move balances and never totals.

use muninn_accounts::events::{
    Annotation, BankAccountId, Movement, Route, TagSet, TransferAmount, TransferDetails,
    TransferEvent,
};
use muninn_core::Uuid;
use muninn_reports::domain::Totals;

use super::balances::{balances, section};
use super::entries::spec;
use super::support::{Outcome, Person, World, both, money, new_id, opening};

/// A transfer in BRL of `minor_units` on `date` between `ends`, source first.
fn transfer(ends: [Uuid; 2], minor_units: i64, date: &str) -> Outcome<TransferDetails> {
    let [source, destination] = ends.map(BankAccountId::from);
    let amount = TransferAmount::new(money(minor_units, "BRL")?)?;
    let movement = Movement::new(Route::new(source, destination)?, amount, date.parse()?);
    let annotation = Annotation::new(None, TagSet::new([])?);
    Ok(TransferDetails::new(movement, annotation))
}

async fn ends(person: &Person) -> Outcome<[Uuid; 2]> {
    let held = opening(1_000, "BRL", "2026-03-01")?;
    let source = person.open("Source", held).await?;
    let destination = person.open("Destination", held).await?;
    person.spends(spec(10, "2026-03-05", source), &[]).await?;
    Ok([source, destination])
}

/// The start and end of each account in `month`, `[[source], [destination]]`.
async fn held(person: &Person, ends: [Uuid; 2], month: &str) -> Outcome<[[i64; 2]; 2]> {
    let report = person.month(month).await?;
    let [source, destination] = ends.map(|account| balances(&report, account));
    let both = |found: Option<[Option<i64>; 2]>| match found {
        Some([Some(start), Some(end)]) => Ok([start, end]),
        _ => Err("no balances"),
    };
    Ok([both(source)?, both(destination)?])
}

async fn totals(person: &Person) -> Outcome<Totals> {
    let march = person.month("2026-03").await?;
    Ok(section(&march, "BRL").ok_or("no section")?.totals())
}

async fn register(person: &Person, transfer_id: Uuid, moved: TransferDetails) -> Outcome<()> {
    let registered = TransferEvent::Registered(moved);
    person.transfer(transfer_id, registered).await
}

/// One transfer in March and one before both openings.
async fn registered(person: &Person, ends: [Uuid; 2]) -> Outcome<Uuid> {
    let first = new_id();
    register(person, first, transfer(ends, 300, "2026-03-10")?).await?;
    register(person, new_id(), transfer(ends, 7, "2026-02-01")?).await?;
    Ok(first)
}

async fn march_and_april(person: &Person, ends: [Uuid; 2]) -> Outcome<[[[i64; 2]; 2]; 2]> {
    let march = held(person, ends, "2026-03").await?;
    Ok([march, held(person, ends, "2026-04").await?])
}

async fn moved_between_accounts(world: World) -> Outcome<()> {
    let person = world.person();
    let ends = ends(&person).await?;
    let before = totals(&person).await?;
    registered(&person, ends).await?;
    let found = march_and_april(&person, ends).await?;
    let march = [[1_000, 690], [1_000, 1_300]];
    assert_eq!(found, [march, [[690, 690], [1_300, 1_300]]]);
    assert_eq!(totals(&person).await?, before);
    Ok(())
}

async fn amended_then_voided(world: World) -> Outcome<()> {
    let person = world.person();
    let ends = ends(&person).await?;
    let first = registered(&person, ends).await?;
    let later = TransferEvent::Amended(transfer(ends, 100, "2026-04-02")?);
    person.transfer(first, later).await?;
    let amended = held(&person, ends, "2026-04").await?;
    person.transfer(first, TransferEvent::Voided).await?;
    let found = [amended, held(&person, ends, "2026-04").await?];
    let voided = [[990, 990], [1_000, 1_000]];
    assert_eq!(found, [[[990, 890], [1_000, 1_100]], voided]);
    Ok(())
}

async fn another_persons_transfer(world: World) -> Outcome<()> {
    let person = world.person();
    let ends = ends(&person).await?;
    let stranger = world.person();
    let moved = transfer(ends, 300, "2026-03-10")?;
    stranger
        .transfer(new_id(), TransferEvent::Registered(moved))
        .await?;
    let untouched = [[1_000, 990], [1_000, 1_000]];
    assert_eq!(held(&person, ends, "2026-03").await?, untouched);
    Ok(())
}

#[test]
fn a_transfer_moves_both_balances_and_no_total() {
    both(|world| Box::pin(moved_between_accounts(world)));
}

#[test]
fn another_persons_transfer_moves_nothing() {
    both(|world| Box::pin(another_persons_transfer(world)));
}

#[test]
fn an_amendment_and_a_void_move_the_balances_back() {
    both(|world| Box::pin(amended_then_voided(world)));
}

/// Each transfer of `month`, as `date amount`.
async fn listed(person: &Person, month: &str) -> Outcome<Vec<String>> {
    let report = person.month(month).await?;
    let found = section(&report, "BRL").ok_or("no section")?.detail();
    let rows = found.transfers().iter().map(|found| {
        let moved = found.moved();
        format!("{} {}", moved.date(), moved.amount().minor_units())
    });
    Ok(rows.collect())
}

async fn listed_until_voided(world: World) -> Outcome<()> {
    let person = world.person();
    let ends = ends(&person).await?;
    let first = registered(&person, ends).await?;
    assert_eq!(listed(&person, "2026-03").await?, ["2026-03-10 300"]);
    person.transfer(first, TransferEvent::Voided).await?;
    assert_eq!(listed(&person, "2026-03").await?.len(), 0);
    Ok(())
}

#[test]
fn a_month_lists_its_transfers_until_they_are_voided() {
    both(|world| Box::pin(listed_until_voided(world)));
}
