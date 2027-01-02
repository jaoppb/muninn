//! Every card row of a month names its card as it is now: name, icon and whether it is archived.

use muninn_banks::events::{BankEvent, BankName};
use muninn_cards::events::{
    BankId, CardBank, CardDetails, CardEvent, CardLabels, CardName, Registration, Revision,
};
use muninn_core::icon::Icon;
use muninn_reports::domain::{Card, CardAmount, DueCard, Falling, Section, Standing};

use super::scene::{Scene, banks_at, brl, registration, scene, tell, tell_bank};
use super::support::{Outcome, TOLD, World, both, new_id};

/// The name, icon and standing of a card row.
type Named = (String, Option<&'static str>, Standing);

fn named(card: &Card) -> Named {
    let label = card.label();
    let name = label.title().as_str().to_owned();
    (name, label.icon().map(Icon::key), label.standing())
}

/// The card of the first row of each block that lists cards: spent, left, due and statements.
fn rows(found: &Section) -> Vec<Named> {
    let detail = found.detail();
    let spent = detail.by_card().first().map(CardAmount::card);
    let left = detail.left().by_card().first().map(CardAmount::card);
    let due = found.due().cards().first().map(DueCard::card);
    let falling = detail.statements_due().first().map(Falling::card);
    let cards = [spent, left, due, falling].into_iter();
    cards.flatten().map(named).collect()
}

/// A purchase of March on the card of `scene`, paid in March.
async fn bought_and_paid(scene: &Scene) -> Outcome<()> {
    scene.buys((300, "2026-03-05"), &[]).await?;
    let dates = ("2026-03-10", "2026-03-12");
    scene.settles(dates, (300, None)).await?;
    Ok(())
}

async fn march(scene: &Scene) -> Outcome<Vec<Named>> {
    let report = scene.march().await?;
    Ok(rows(brl(&report)?))
}

fn renamed(name: &str, bank: muninn_core::Uuid) -> Outcome<CardDetails> {
    let found = registration(bank)?;
    let bank = CardBank::new(BankId::from(bank));
    let labels = CardLabels::new(CardName::parse(name)?, bank);
    Ok(CardDetails::new(labels, found.limit(), found.cycle()))
}

async fn redraw(scene: &Scene, key: Option<&str>) -> Outcome<()> {
    let icon = key.map(Icon::parse).transpose()?;
    tell(&scene.person, scene.card, CardEvent::IconChanged(icon)).await
}

/// Changes the icon and then edits, which keeps it.
async fn redrawn_and_renamed(scene: &Scene) -> Outcome<()> {
    redraw(scene, Some("star")).await?;
    let edited = CardEvent::Edited(Revision::new(renamed("Black", scene.bank)?));
    tell(&scene.person, scene.card, edited).await
}

async fn archived_and_redrawn(scene: &Scene) -> Outcome<()> {
    scene.archives_the_card().await?;
    redraw(scene, Some("gas")).await
}

async fn assert_rows(scene: &Scene, name: &str, drawn: (Option<&str>, Standing)) -> Outcome<()> {
    let (icon, standing) = drawn;
    let found = format!("{:?}", march(scene).await?);
    let expected = vec![(name.to_owned(), icon, standing); 4];
    assert_eq!(found, format!("{expected:?}"));
    Ok(())
}

async fn card_rows_follow_the_card(world: World) -> Outcome<()> {
    let scene = scene(world).await?;
    bought_and_paid(&scene).await?;
    assert_rows(&scene, "Nu", (None, Standing::Active)).await?;
    redrawn_and_renamed(&scene).await?;
    assert_rows(&scene, "Black", (Some("star"), Standing::Active)).await?;
    archived_and_redrawn(&scene).await?;
    assert_rows(&scene, "Black", (Some("gas"), Standing::Archived(TOLD))).await
}

/// Puts another card, registered with `key`, in the place of the one of `scene`.
async fn registered_as(scene: &mut Scene, key: &str) -> Outcome<()> {
    scene.card = new_id();
    let drawn = Registration::from(registration(scene.bank)?).drawn(Icon::parse(key).ok());
    tell(&scene.person, scene.card, CardEvent::Registered(drawn)).await
}

async fn card_rows_take_the_icon_of_the_registration(world: World) -> Outcome<()> {
    let mut scene = scene(world).await?;
    registered_as(&mut scene, "wallet").await?;
    bought_and_paid(&scene).await?;
    assert_rows(&scene, "Nu", (Some("wallet"), Standing::Active)).await?;
    redraw(&scene, None).await?;
    assert_rows(&scene, "Nu", (None, Standing::Active)).await
}

/// The bank of the first row of each block that lists cards.
fn bank_rows(found: &Section) -> Vec<Named> {
    let detail = found.detail();
    let spent = detail.by_card().first().map(CardAmount::card);
    let left = detail.left().by_card().first().map(CardAmount::card);
    let due = found.due().cards().first().map(DueCard::card);
    let falling = detail.statements_due().first().map(Falling::card);
    let cards = [spent, left, due, falling].into_iter();
    let labels = cards.flatten().map(|card| card.bank().label());
    let named = labels.map(|label| {
        let name = label.title().as_str().to_owned();
        (name, label.icon().map(Icon::key), label.standing())
    });
    named.collect()
}

async fn assert_banks(scene: &Scene, name: &str, drawn: (Option<&str>, Standing)) -> Outcome<()> {
    let (icon, standing) = drawn;
    let report = scene.march().await?;
    let found = format!("{:?}", bank_rows(brl(&report)?));
    let expected = vec![(name.to_owned(), icon, standing); 4];
    assert_eq!(found, format!("{expected:?}"));
    Ok(())
}

async fn told(scene: &Scene, events: [BankEvent; 2]) -> Outcome<()> {
    for event in events {
        tell_bank(&scene.person, scene.bank, event).await?;
    }
    Ok(())
}

async fn card_rows_follow_the_bank(world: World) -> Outcome<()> {
    let scene = scene(world).await?;
    bought_and_paid(&scene).await?;
    assert_banks(&scene, "Nubank", (None, Standing::Active)).await?;
    let renamed_bank = BankEvent::Renamed(BankName::parse("Roxo")?);
    let drawn = BankEvent::IconChanged(Some(Icon::parse("vault")?));
    told(&scene, [renamed_bank, drawn]).await?;
    assert_banks(&scene, "Roxo", (Some("vault"), Standing::Active)).await?;
    archived_and_brought_back(&scene).await
}

async fn archived_and_brought_back(scene: &Scene) -> Outcome<()> {
    tell_bank(&scene.person, scene.bank, BankEvent::Archived).await?;
    assert_banks(scene, "Roxo", (Some("vault"), Standing::Archived(TOLD))).await?;
    tell_bank(&scene.person, scene.bank, BankEvent::Unarchived).await?;
    assert_banks(scene, "Roxo", (Some("vault"), Standing::Active)).await
}

async fn card_rows_follow_a_change_of_bank(world: World) -> Outcome<()> {
    let scene = scene(world).await?;
    bought_and_paid(&scene).await?;
    let other = banks_at(&scene.person, "Inter").await?;
    let edited = CardEvent::Edited(Revision::new(renamed("Nu", other)?));
    tell(&scene.person, scene.card, edited).await?;
    assert_banks(&scene, "Inter", (None, Standing::Active)).await
}

#[test]
fn every_card_row_names_the_bank_of_its_card_as_it_is_now() {
    both(|world| Box::pin(card_rows_follow_the_bank(world)));
    both(|world| Box::pin(card_rows_follow_a_change_of_bank(world)));
}

#[test]
fn every_card_row_follows_the_name_icon_and_archiving_of_its_card() {
    both(|world| Box::pin(card_rows_follow_the_card(world)));
}

#[test]
fn every_card_row_starts_with_the_icon_of_the_registration() {
    both(|world| Box::pin(card_rows_take_the_icon_of_the_registration(world)));
}
