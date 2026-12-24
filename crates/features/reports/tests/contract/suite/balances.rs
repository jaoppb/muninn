//! Balances around the opening date, and which accounts a month lists.

use muninn_accounts::events::AccountEvent;
use muninn_core::Uuid;
use muninn_core::money::Money;
use muninn_reports::domain::{MonthReport, Section};

use super::entries::spec;
use super::support::{Outcome, Person, World, both, opening};

/// The section of `currency`.
pub(super) fn section<'report>(
    report: &'report MonthReport,
    currency: &str,
) -> Option<&'report Section> {
    let mut sections = report.sections().iter();
    sections.find(|section| section.totals().currency().code() == currency)
}

/// The start and end balances of `account`, `None` when it is not listed.
pub(super) fn balances(report: &MonthReport, account: Uuid) -> Option<[Option<i64>; 2]> {
    let rows = report.sections().iter().flat_map(Section::accounts);
    let mut rows = rows.filter(|row| Uuid::from(row.account().account_id()) == account);
    let row = rows.next()?;
    let balances = row.balances();
    Some([balances.start(), balances.end()].map(|money| money.map(Money::minor_units)))
}

/// Asserts the balances of `account` in each month.
async fn assert_balances(
    person: &Person,
    account: Uuid,
    months: &[(&str, Option<[Option<i64>; 2]>)],
) -> Outcome<()> {
    for (month, expected) in months {
        let found = balances(&person.month(month).await?, account);
        assert_eq!(found, *expected, "{month}");
    }
    Ok(())
}

/// An account opened on 2026-03-10 with entries on both sides of that day.
async fn opened_in_march(person: &Person) -> Outcome<Uuid> {
    let held = opening(10_000, "BRL", "2026-03-10")?;
    let account = person.open("Conta", held).await?;
    person.spends(spec(700, "2026-03-05", account), &[]).await?;
    person.spends(spec(300, "2026-03-10", account), &[]).await?;
    person.earns(spec(50, "2026-04-02", account), &[]).await?;
    person.spends(spec(9, "2026-02-20", account), &[]).await?;
    Ok(account)
}

async fn around_the_opening(world: World) -> Outcome<()> {
    let person = world.person();
    let account = opened_in_march(&person).await?;
    let months = [
        ("2026-01", None),
        ("2026-02", Some([None, None])),
        ("2026-03", Some([None, Some(9_700)])),
        ("2026-04", Some([Some(9_700), Some(9_750)])),
        ("2026-09", Some([Some(9_750), Some(9_750)])),
    ];
    assert_balances(&person, account, &months).await?;
    let march = person.month("2026-03").await?;
    let totals = section(&march, "BRL").ok_or("no section")?.totals();
    assert_eq!(totals.expenses().minor_units(), 1_000);
    Ok(())
}

/// An account opened on 2026-01-15 with one expense a month.
async fn opened_in_january(person: &Person) -> Outcome<Uuid> {
    let held = opening(100, "BRL", "2026-01-15")?;
    let account = person.open("Conta", held).await?;
    person.spends(spec(1, "2026-01-20", account), &[]).await?;
    person.spends(spec(2, "2026-02-20", account), &[]).await?;
    person.spends(spec(4, "2026-03-20", account), &[]).await?;
    Ok(account)
}

async fn corrected_and_opened_on_the_first(world: World) -> Outcome<()> {
    let person = world.person();
    let account = opened_in_january(&person).await?;
    let before = [("2026-03", Some([Some(97), Some(93)]))];
    assert_balances(&person, account, &before).await?;
    let held = opening(1_000, "BRL", "2026-02-01")?;
    let corrected = AccountEvent::OpeningCorrected(held);
    person.account(account, corrected).await?;
    let after = [
        ("2026-02", Some([Some(1_000), Some(998)])),
        ("2026-03", Some([Some(998), Some(994)])),
    ];
    assert_balances(&person, account, &after).await
}

/// Three archived accounts: an empty one, one holding money and one emptied in February.
async fn three_archived(person: &Person) -> Outcome<[Uuid; 3]> {
    let new_year = "2026-01-01";
    let empty = person.open("Empty", opening(0, "BRL", new_year)?).await?;
    let held = person.open("Held", opening(5, "BRL", new_year)?).await?;
    let used = person.open("Used", opening(3, "BRL", new_year)?).await?;
    person.spends(spec(3, "2026-02-02", used), &[]).await?;
    for account in [empty, held, used] {
        person.account(account, AccountEvent::Archived).await?;
    }
    Ok([empty, held, used])
}

async fn archived(world: World) -> Outcome<()> {
    let person = world.person();
    let [empty, held, used] = three_archived(&person).await?;
    let february = person.month("2026-02").await?;
    assert_eq!(balances(&february, empty), None);
    assert_eq!(balances(&february, held), Some([Some(5), Some(5)]));
    assert_eq!(balances(&february, used), Some([Some(3), Some(0)]));
    assert_eq!(balances(&person.month("2026-03").await?, used), None);
    Ok(())
}

#[test]
fn balances_are_null_before_the_opening_date_and_count_from_it() {
    both(|world| Box::pin(around_the_opening(world)));
}

#[test]
fn correcting_an_opening_moves_every_balance() {
    both(|world| Box::pin(corrected_and_opened_on_the_first(world)));
}

#[test]
fn an_archived_account_stays_while_it_holds_money_or_has_entries() {
    both(|world| Box::pin(archived(world)));
}
