//! Choosing, clearing and the version a change states.

use muninn_core::ids::UserId;
use muninn_preferences::application::{Preferences, WriteError};
use muninn_preferences::domain::ZoneSettings;

use super::support::{Outcome, World, asking, memory, run, sqlite, user};

async fn a_choice_is_kept_and_cleared<R: Preferences>(world: World<R>) -> Outcome<()> {
    let actor = user();
    world.serve("Europe/Lisbon").await?;
    let chosen = world.choose(actor, Some("asia/tokyo")).await?;
    assert_eq!(chosen.effective().name(), "Asia/Tokyo");
    assert_eq!(chosen.default_zone().name(), "Europe/Lisbon");
    unchanged_writes_nothing(&world, actor, &chosen).await?;
    cleared_follows_the_default(&world, actor, chosen).await
}

/// The same choice again keeps the version, and a change that saw none is stale.
async fn unchanged_writes_nothing<R: Preferences>(
    world: &World<R>,
    actor: UserId,
    chosen: &ZoneSettings,
) -> Outcome<()> {
    let again = world.choose(actor, Some("Asia/Tokyo")).await?;
    assert_eq!(again.choice().version(), chosen.choice().version());
    assert!(world.book.choose(asking(actor, None)).await.is_err());
    Ok(())
}

async fn cleared_follows_the_default<R: Preferences>(
    world: &World<R>,
    actor: UserId,
    chosen: ZoneSettings,
) -> Outcome<()> {
    let cleared = world.choose(actor, None).await?;
    assert_eq!(cleared.choice().zone(), None);
    assert_eq!(cleared.effective().name(), "Europe/Lisbon");
    assert_ne!(cleared.choice().version(), chosen.choice().version());
    Ok(())
}

async fn one_of_two_writers_loses<R: Preferences>(world: World<R>) -> Outcome<()> {
    let actor = user();
    let zone = Some("Asia/Tokyo".parse()?);
    world.book.choose(asking(actor, zone)).await?;
    let late = world.book.choose(asking(actor, Some("UTC".parse()?))).await;
    let stale = format!("{}", WriteError::Stale);
    assert_eq!(late.err().map(|error| error.to_string()), Some(stale));
    Ok(())
}

#[test]
fn a_choice_is_kept_and_cleared_in_memory() {
    run(a_choice_is_kept_and_cleared(memory())).unwrap();
}

#[test]
fn a_choice_is_kept_and_cleared_on_sqlite() {
    run(a_choice_is_kept_and_cleared(sqlite().unwrap())).unwrap();
}

#[test]
fn one_of_two_writers_loses_in_memory() {
    run(one_of_two_writers_loses(memory())).unwrap();
}

#[test]
fn one_of_two_writers_loses_on_sqlite() {
    run(one_of_two_writers_loses(sqlite().unwrap())).unwrap();
}
