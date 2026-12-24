//! One scripted history: per currency totals, tags, corrections, renames and rebuilding.

use muninn_accounts::events::{AccountEvent, AccountName};
use muninn_core::Uuid;
use muninn_entries::events::{ItemEvent, Name};
use muninn_reports::domain::{MonthReport, Overlap, Totals};
use muninn_shared::store::read_models::Selection;

use super::balances::section;
use super::entries::spec;
use super::entries::{Act, Spec};
use super::support::{Outcome, Person, World, both, opening, run, sqlite};

/// The ids of a history.
struct Script {
    person: Person,
    brl: Uuid,
    food: Uuid,
    trip: Uuid,
    dinner: Uuid,
}

/// An account in each currency and two tags.
async fn furnished(person: &Person) -> Outcome<[Uuid; 4]> {
    let new_year = "2026-01-01";
    let brl = person
        .open("Conta", opening(1_000, "BRL", new_year)?)
        .await?;
    let usd = person.open("Wise", opening(20, "USD", new_year)?).await?;
    let food = person.tagged("Food").await?;
    let trip = person.tagged("Trip").await?;
    Ok([brl, usd, food, trip])
}

async fn scripted(world: World) -> Outcome<Script> {
    let person = world.person();
    let [brl, usd, food, trip] = furnished(&person).await?;
    let both = [food, trip];
    let dinner = person.spends(spec(100, "2026-03-02", brl), &both).await?;
    person.spends(spec(30, "2026-03-31", brl), &[]).await?;
    person.earns(spec(500, "2026-03-05", brl), &[food]).await?;
    let dollars = Spec {
        currency: "USD",
        ..spec(7, "2026-03-09", usd)
    };
    person.spends(dollars, &[trip]).await?;
    Ok(Script {
        person,
        brl,
        food,
        trip,
        dinner,
    })
}

fn pair(totals: Totals) -> [i64; 2] {
    [
        totals.income().minor_units(),
        totals.expenses().minor_units(),
    ]
}

/// The name and totals of each tag, sorted by name, then the untagged totals.
fn tags(report: &MonthReport, currency: &str) -> Outcome<Vec<(String, [i64; 2])>> {
    let by_tag = section(report, currency).ok_or("no section")?.by_tag();
    let rows = by_tag.tags().iter();
    let mut tags: Vec<_> = rows
        .map(|row| {
            (
                row.tag().label().title().as_str().to_owned(),
                pair(row.totals()),
            )
        })
        .collect();
    tags.sort();
    tags.push((String::new(), pair(by_tag.untagged())));
    Ok(tags)
}

fn named(tags: &[(&str, [i64; 2])]) -> Vec<(String, [i64; 2])> {
    tags.iter()
        .map(|(name, sum)| ((*name).to_owned(), *sum))
        .collect()
}

/// Asserts the tags of a currency in a month.
fn assert_tags(report: &MonthReport, currency: &str, expected: &[(&str, [i64; 2])]) {
    assert_eq!(tags(report, currency).unwrap(), named(expected));
}

/// Asserts the totals of a currency and whether its tags overlap.
fn assert_section(report: &MonthReport, currency: &str, (totals, overlap): ([i64; 2], Overlap)) {
    let found = section(report, currency).unwrap();
    assert_eq!(pair(found.totals()), totals);
    assert_eq!(found.by_tag().overlap(), overlap);
}

async fn per_currency(world: World) -> Outcome<()> {
    let script = scripted(world).await?;
    let march = script.person.month("2026-03").await?;
    assert_eq!(march.sections().len(), 2);
    assert_section(&march, "BRL", ([500, 130], Overlap::Shared));
    assert_section(&march, "USD", ([0, 7], Overlap::Disjoint));
    let expected = [("Food", [500, 100]), ("Trip", [0, 100]), ("", [0, 30])];
    assert_tags(&march, "BRL", &expected);
    assert_tags(&march, "USD", &[("Trip", [0, 7]), ("", [0, 0])]);
    Ok(())
}

/// Moves the dinner to February, keeping only the food tag.
async fn amended(script: &Script) -> Outcome<()> {
    let moved = spec(60, "2026-02-10", script.brl);
    let act = Act::Amend(&moved, &[script.food]);
    script.person.expense(script.dinner, act).await
}

async fn corrections(world: World) -> Outcome<()> {
    let script = scripted(world).await?;
    amended(&script).await?;
    let march = script.person.month("2026-03").await?;
    assert_section(&march, "BRL", ([500, 30], Overlap::Disjoint));
    assert_tags(&march, "BRL", &[("Food", [500, 0]), ("", [0, 30])]);
    let february = script.person.month("2026-02").await?;
    assert_tags(&february, "BRL", &[("Food", [0, 60]), ("", [0, 0])]);
    script.person.expense(script.dinner, Act::Void).await?;
    let february = script.person.month("2026-02").await?;
    assert_tags(&february, "BRL", &[("", [0, 0])]);
    Ok(())
}

async fn retitled(script: &Script) -> Outcome<()> {
    let person = &script.person;
    let groceries = ItemEvent::Renamed(Name::parse("Groceries")?);
    person.tag(script.food, groceries).await?;
    person.tag(script.trip, ItemEvent::Archived).await?;
    let name = AccountName::parse("Principal")?;
    person
        .account(script.brl, AccountEvent::Renamed(name))
        .await
}

async fn renames(world: World) -> Outcome<()> {
    let script = scripted(world).await?;
    retitled(&script).await?;
    let march = script.person.month("2026-03").await?;
    let brl = section(&march, "BRL").ok_or("no BRL")?;
    let account = brl.accounts().first().ok_or("no account")?.account();
    assert_eq!(account.label().title().as_str(), "Principal");
    let found = tags(&march, "BRL")?;
    let first = found.first().map(|(name, _)| name.as_str());
    assert_eq!(first, Some("Groceries"));
    Ok(())
}

async fn every_month(person: &Person) -> Outcome<Vec<MonthReport>> {
    let mut reports = Vec::new();
    for month in ["2025-12", "2026-01", "2026-02", "2026-03", "2026-04"] {
        reports.push(person.month(month).await?);
    }
    Ok(reports)
}

/// The history with an amendment, a void, a rename, a correction and an archive.
async fn busy(world: World) -> Outcome<Script> {
    let script = scripted(world).await?;
    amended(&script).await?;
    let person = &script.person;
    let eight = spec(8, "2026-03-01", script.brl);
    let gone = person.spends(eight, &[script.trip]).await?;
    person.expense(gone, Act::Void).await?;
    retitled(&script).await?;
    let held = opening(2_000, "BRL", "2026-02-15")?;
    let corrected = AccountEvent::OpeningCorrected(held);
    person.account(script.brl, corrected).await?;
    Ok(script)
}

async fn rebuilt() -> Outcome<()> {
    let world = sqlite().await?;
    let script = busy(world.clone()).await?;
    let applied = every_month(&script.person).await?;
    let World::Sqlite(store) = &world else {
        return Err("not SQLite".into());
    };
    let selection = Selection::Named("reports.months".to_owned());
    store.rebuild(&selection).await?;
    assert_eq!(every_month(&script.person).await?, applied);
    Ok(())
}

#[test]
fn each_currency_has_its_own_totals_and_tags() {
    both(|world| Box::pin(per_currency(world)));
}

#[test]
fn amending_and_voiding_correct_past_months() {
    both(|world| Box::pin(corrections(world)));
}

#[test]
fn a_rename_shows_in_every_month() {
    both(|world| Box::pin(renames(world)));
}

#[test]
fn a_rebuild_gives_the_same_months_as_incremental_application() {
    run(rebuilt()).unwrap().unwrap();
}
