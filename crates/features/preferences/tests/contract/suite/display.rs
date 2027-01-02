//! Choosing a language and a theme.

use muninn_core::locale::Locale;
use muninn_preferences::application::{PreferenceRefusal, Preferences, WriteError};
use muninn_preferences::domain::{Display, DisplayEvent, Theme};

use super::support::{Outcome, World, memory, pick, picking, run, sqlite, user};

const DARK: DisplayEvent = DisplayEvent::ThemeChosen(Theme::Dark);
const PORTUGUESE: DisplayEvent = DisplayEvent::LocaleChosen(Locale::PtBr);

fn shown(display: Display) -> (Option<Locale>, Option<Theme>) {
    let locale = display.locale().map(|pick| pick.value());
    (locale, display.theme().map(|pick| pick.value()))
}

async fn keeps_each_choice<R: Preferences>(world: World<R>) -> Outcome<()> {
    let owner = user();
    assert_eq!(world.book.display(owner).await?, Display::default());
    pick(&world, owner, PORTUGUESE).await?;
    pick(&world, owner, DARK).await?;
    pick(&world, owner, DisplayEvent::ThemeChosen(Theme::Light)).await?;
    let found = shown(world.book.display(owner).await?);
    assert_eq!(found, (Some(Locale::PtBr), Some(Theme::Light)));
    Ok(())
}

async fn choosing_again_changes_nothing<R: Preferences>(world: World<R>) -> Outcome<()> {
    let owner = user();
    let first = pick(&world, owner, DARK).await?;
    assert_eq!(pick(&world, owner, DARK).await?, first);
    Ok(())
}

async fn refuses_a_version_that_moved_on<R: Preferences>(world: World<R>) -> Outcome<()> {
    let owner = user();
    pick(&world, owner, DARK).await?;
    let asked = picking(owner, DisplayEvent::ThemeChosen(Theme::Light));
    let refused = world.book.pick(asked).await;
    let stale: Result<Display, _> = Err(PreferenceRefusal::Write(WriteError::Stale));
    assert_eq!(format!("{refused:?}"), format!("{stale:?}"));
    Ok(())
}

#[test]
fn each_choice_is_kept_in_memory() {
    run(keeps_each_choice(memory())).unwrap();
}

#[test]
fn each_choice_is_kept_on_sqlite() {
    run(keeps_each_choice(sqlite().unwrap())).unwrap();
}

#[test]
fn choosing_what_is_chosen_changes_nothing_in_memory() {
    run(choosing_again_changes_nothing(memory())).unwrap();
}

#[test]
fn choosing_what_is_chosen_changes_nothing_on_sqlite() {
    run(choosing_again_changes_nothing(sqlite().unwrap())).unwrap();
}

#[test]
fn a_stale_choice_is_refused_in_memory() {
    run(refuses_a_version_that_moved_on(memory())).unwrap();
}

#[test]
fn a_stale_choice_is_refused_on_sqlite() {
    run(refuses_a_version_that_moved_on(sqlite().unwrap())).unwrap();
}
