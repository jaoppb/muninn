//! The current icon of the accounts and tags of a month.

use muninn_accounts::events::{
    AccountBank, AccountDetails, AccountEvent, AccountName, Icon, Institution,
};
use muninn_core::Uuid;
use muninn_entries::events::{ItemEvent, Label, Name};

use super::balances::section;
use super::entries::spec;
use super::support::{Outcome, Person, World, both, new_id, opening};

fn icon(key: &str) -> Option<Icon> {
    Icon::parse(key).ok()
}

/// The icon keys of the account rows and of the tag rows of March.
async fn icons(person: &Person) -> Outcome<[Vec<Option<&'static str>>; 2]> {
    let report = person.month("2026-03").await?;
    let section = section(&report, "BRL").ok_or("no section")?;
    let accounts = section.accounts().iter();
    let accounts = accounts.map(|row| row.account().label().icon().map(Icon::key));
    let tags = section.by_tag().tags().iter();
    let tags = tags.map(|row| row.tag().label().icon().map(Icon::key));
    Ok([accounts.collect(), tags.collect()])
}

struct Drawn {
    person: Person,
    account: Uuid,
    tag: Uuid,
}

/// An account and a tag with their icons, and one expense of March using both.
async fn drawn_history(world: World) -> Outcome<Drawn> {
    let person = world.person();
    let account = new_id();
    let details = AccountDetails::new(
        AccountName::parse("Conta")?,
        AccountBank::Institution(Institution::parse("Inter")?),
        opening(0, "BRL", "2026-01-01")?,
    );
    let opened = AccountEvent::Opened(details.drawn(icon("wallet")));
    person.account(account, opened).await?;
    let tag = new_id();
    let label = Label::new(Name::parse("Food")?, icon("cafe"));
    person.tag(tag, ItemEvent::Created(label)).await?;
    person
        .spends(spec(10, "2026-03-02", account), &[tag])
        .await?;
    Ok(Drawn {
        person,
        account,
        tag,
    })
}

async fn redraw(drawn: &Drawn) -> Outcome<()> {
    let changed = AccountEvent::IconChanged(icon("savings"));
    drawn.person.account(drawn.account, changed).await?;
    drawn
        .person
        .tag(drawn.tag, ItemEvent::IconChanged(None))
        .await
}

async fn archive(drawn: &Drawn) -> Outcome<()> {
    let archived = AccountEvent::Archived;
    drawn.person.account(drawn.account, archived).await?;
    drawn.person.tag(drawn.tag, ItemEvent::Archived).await
}

async fn follows_the_icon(world: World) -> Outcome<()> {
    let drawn = drawn_history(world).await?;
    let first = icons(&drawn.person).await?;
    redraw(&drawn).await?;
    let second = icons(&drawn.person).await?;
    archive(&drawn).await?;
    let third = icons(&drawn.person).await?;
    let changed = [vec![Some("savings")], vec![None]];
    let expected = [
        [vec![Some("wallet")], vec![Some("cafe")]],
        changed.clone(),
        changed,
    ];
    assert_eq!([first, second, third], expected);
    Ok(())
}

#[test]
fn a_month_draws_accounts_and_tags_with_their_current_icon() {
    both(|world| Box::pin(follows_the_icon(world)));
}
