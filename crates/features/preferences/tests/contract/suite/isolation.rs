//! Nobody but its owner reads or changes a person's preferences. The use cases name no record but
//! the actor's own, so another's choice can only be reached by mistake.

use muninn_core::ids::UserId;
use muninn_core::locale::Locale;
use muninn_preferences::application::{PreferenceRefusal, Preferences, WriteError};
use muninn_preferences::domain::{Choice, Display, DisplayEvent, Theme, ZoneSettings};

use super::support::{Outcome, World, asking, memory, pick, picking, run, sqlite, user};

/// A stranger sees no choice, and cannot act on the version of the owner's.
async fn sees_nothing<R: Preferences>(world: &World<R>, seen: ZoneSettings) -> Outcome<()> {
    let stranger = user();
    let found = world.book.settings(stranger).await?;
    assert_eq!(found.choice(), &Choice::default());
    let stolen = asking(stranger, None).having_seen(seen.choice().version());
    let refused = world.book.choose(stolen).await;
    let stale: Result<ZoneSettings, _> = Err(PreferenceRefusal::Write(WriteError::Stale));
    assert_eq!(format!("{refused:?}"), format!("{stale:?}"));
    Ok(())
}

async fn keep_to_themselves<R: Preferences>(world: World<R>) -> Outcome<()> {
    let owner = user();
    let own = world.choose(owner, Some("Asia/Tokyo")).await?;
    sees_nothing(&world, own.clone()).await?;
    world.choose(user(), Some("America/Lima")).await?;
    let kept = world.book.settings(owner).await?;
    assert_eq!(kept, own);
    Ok(())
}

async fn sees_no_display<R: Preferences>(world: &World<R>, stranger: UserId) -> Outcome<()> {
    assert_eq!(world.book.display(stranger).await?, Display::default());
    Ok(())
}

async fn keep_their_display<R: Preferences>(world: World<R>) -> Outcome<()> {
    let owner = user();
    let dark = DisplayEvent::ThemeChosen(Theme::Dark);
    let own = pick(&world, owner, dark).await?;
    let stranger = user();
    sees_no_display(&world, stranger).await?;
    let stolen = picking(stranger, dark).having_seen(own.version_of(dark));
    assert!(world.book.pick(stolen).await.is_err());
    pick(&world, stranger, DisplayEvent::LocaleChosen(Locale::PtBr)).await?;
    assert_eq!(world.book.display(owner).await?, own);
    Ok(())
}

#[test]
fn preferences_in_memory_keep_to_themselves() {
    run(keep_to_themselves(memory())).unwrap();
}

#[test]
fn preferences_on_sqlite_keep_to_themselves() {
    run(keep_to_themselves(sqlite().unwrap())).unwrap();
}

#[test]
fn language_and_theme_in_memory_keep_to_themselves() {
    run(keep_their_display(memory())).unwrap();
}

#[test]
fn language_and_theme_on_sqlite_keep_to_themselves() {
    run(keep_their_display(sqlite().unwrap())).unwrap();
}
