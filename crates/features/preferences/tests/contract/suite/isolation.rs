//! Nobody but its owner reads or changes a person's time zone. The use cases name no record but
//! the actor's own, so another's choice can only be reached by mistake.

use muninn_preferences::application::{PreferenceRefusal, Preferences, WriteError};
use muninn_preferences::domain::{Choice, ZoneSettings};

use super::support::{Outcome, World, asking, memory, run, sqlite, user};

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

#[test]
fn preferences_in_memory_keep_to_themselves() {
    run(keep_to_themselves(memory())).unwrap();
}

#[test]
fn preferences_on_sqlite_keep_to_themselves() {
    run(keep_to_themselves(sqlite().unwrap())).unwrap();
}
