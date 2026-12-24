//! The current color of the accounts and tags of a month.

use muninn_accounts::events::{
    AccountBank, AccountDetails, AccountEvent, AccountName, Color, Institution,
};
use muninn_banks::events::BankEvent;
use muninn_cards::events::CardEvent;
use muninn_core::Uuid;
use muninn_entries::events::{ItemEvent, Label, Name};

use super::balances::section;
use super::entries::spec;
use super::scene::{Scene, brl, scene, tell, tell_bank};
use super::support::{Outcome, Person, World, both, new_id, opening};

fn color(key: &str) -> Option<Color> {
    Color::parse(key).ok()
}

/// The color keys of the account rows and of the tag rows of March.
async fn colors(person: &Person) -> Outcome<[Vec<Option<&'static str>>; 2]> {
    let report = person.month("2026-03").await?;
    let section = section(&report, "BRL").ok_or("no section")?;
    let accounts = section.accounts().iter();
    let accounts = accounts.map(|row| row.account().label().color().map(Color::key));
    let tags = section.by_tag().tags().iter();
    let tags = tags.map(|row| row.tag().label().color().map(Color::key));
    Ok([accounts.collect(), tags.collect()])
}

struct Tinted {
    person: Person,
    account: Uuid,
    tag: Uuid,
}

/// An account and a tag with their colors, and one expense of March using both.
async fn tinted_history(world: World) -> Outcome<Tinted> {
    let person = world.person();
    let account = new_id();
    let details = AccountDetails::new(
        AccountName::parse("Conta")?,
        AccountBank::Institution(Institution::parse("Inter")?),
        opening(0, "BRL", "2026-01-01")?,
    );
    let opened = AccountEvent::Opened(details.tinted(color("teal")));
    person.account(account, opened).await?;
    let tag = new_id();
    let label = Label::new(Name::parse("Food")?, None).tinted(color("amber"));
    person.tag(tag, ItemEvent::Created(label)).await?;
    person
        .spends(spec(10, "2026-03-02", account), &[tag])
        .await?;
    Ok(Tinted {
        person,
        account,
        tag,
    })
}

async fn retint(tinted: &Tinted) -> Outcome<()> {
    let changed = AccountEvent::ColorChanged(color("red"));
    tinted.person.account(tinted.account, changed).await?;
    tinted
        .person
        .tag(tinted.tag, ItemEvent::ColorChanged(None))
        .await
}

async fn archive(tinted: &Tinted) -> Outcome<()> {
    let archived = AccountEvent::Archived;
    tinted.person.account(tinted.account, archived).await?;
    tinted.person.tag(tinted.tag, ItemEvent::Archived).await
}

async fn follows_the_color(world: World) -> Outcome<()> {
    let tinted = tinted_history(world).await?;
    let first = colors(&tinted.person).await?;
    retint(&tinted).await?;
    let second = colors(&tinted.person).await?;
    archive(&tinted).await?;
    let third = colors(&tinted.person).await?;
    let changed = [vec![Some("red")], vec![None]];
    let expected = [
        [vec![Some("teal")], vec![Some("amber")]],
        changed.clone(),
        changed,
    ];
    assert_eq!([first, second, third], expected);
    Ok(())
}

#[test]
fn a_month_draws_accounts_and_tags_with_their_current_color() {
    both(|world| Box::pin(follows_the_color(world)));
}

/// The color of the card and of its bank, on the first card row of what was spent.
async fn card_colors(scene: &Scene) -> Outcome<[Option<&'static str>; 2]> {
    let report = scene.march().await?;
    let spent = brl(&report)?.detail().by_card();
    let card = spent.first().ok_or("no card row")?.card();
    let labels = [card.label(), card.bank().label()];
    Ok(labels.map(|label| label.color().map(Color::key)))
}

async fn tints(scene: &Scene) -> Outcome<()> {
    let tinted = CardEvent::ColorChanged(color("pink"));
    tell(&scene.person, scene.card, tinted).await?;
    let banked = BankEvent::ColorChanged(color("blue"));
    tell_bank(&scene.person, scene.bank, banked).await
}

async fn follows_card_and_bank(world: World) -> Outcome<()> {
    let scene = scene(world).await?;
    scene.buys((300, "2026-03-05"), &[]).await?;
    assert_eq!(card_colors(&scene).await?, [None, None]);
    tints(&scene).await?;
    assert_eq!(card_colors(&scene).await?, [Some("pink"), Some("blue")]);
    Ok(())
}

#[test]
fn every_card_row_follows_the_color_of_its_card_and_bank() {
    both(|world| Box::pin(follows_card_and_bank(world)));
}
