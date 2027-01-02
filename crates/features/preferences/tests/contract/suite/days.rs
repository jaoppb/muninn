//! Which day it is for a person, across zones, their changes and summer time.

use muninn_preferences::application::Preferences;

use super::support::{Outcome, World, days, memory, run, sqlite, user};

async fn two_people_in_different_zones<R: Preferences>(world: World<R>) -> Outcome<()> {
    let (east, west) = (user(), user());
    world.set("2027-01-01T00:00:00Z")?;
    world.choose(east, Some("Asia/Tokyo")).await?;
    world.choose(west, Some("America/Sao_Paulo")).await?;
    let around_tokyo = ["2027-03-10T14:59:59Z", "2027-03-10T15:00:00Z"];
    let found = days(&world, east, around_tokyo).await?;
    assert_eq!(found, ["2027-03-10", "2027-03-11"]);
    let later = ["2027-03-10T15:00:00Z", "2027-03-11T03:00:00Z"];
    let found = days(&world, west, later).await?;
    assert_eq!(found, ["2027-03-10", "2027-03-11"]);
    Ok(())
}

async fn midnight_moves_with_summer_time<R: Preferences>(world: World<R>) -> Outcome<()> {
    let actor = user();
    world.set("2027-01-01T12:00:00Z")?;
    world.choose(actor, Some("America/New_York")).await?;
    let midnights = [
        "2027-03-14T04:59:59Z",
        "2027-03-14T05:00:00Z",
        "2027-03-15T03:59:59Z",
        "2027-03-15T04:00:00Z",
    ];
    let found = days(&world, actor, midnights).await?;
    let expected = ["2027-03-13", "2027-03-14", "2027-03-14", "2027-03-15"];
    assert_eq!(found, expected);
    Ok(())
}

async fn moving_west_never_takes_a_day_back<R: Preferences>(world: World<R>) -> Outcome<()> {
    let actor = user();
    world.set("2027-03-01T00:00:00Z")?;
    world.choose(actor, Some("Asia/Tokyo")).await?;
    let before = days(&world, actor, ["2027-03-10T16:00:00Z"]).await?;
    assert_eq!(before, ["2027-03-11"]);
    world.choose(actor, Some("America/Sao_Paulo")).await?;
    let after = [
        "2027-03-10T16:00:00Z",
        "2027-03-12T02:59:59Z",
        "2027-03-12T03:00:00Z",
    ];
    let found = days(&world, actor, after).await?;
    assert_eq!(found, ["2027-03-11", "2027-03-11", "2027-03-12"]);
    Ok(())
}

async fn the_default_moves_only_who_follows_it<R: Preferences>(world: World<R>) -> Outcome<()> {
    let (follower, chooser) = (user(), user());
    world.set("2027-03-01T00:00:00Z")?;
    world.serve("Asia/Tokyo").await?;
    world.choose(chooser, Some("Asia/Tokyo")).await?;
    world.set("2027-03-10T16:00:00Z")?;
    world.serve("America/Sao_Paulo").await?;
    let moments = ["2027-03-10T16:00:00Z", "2027-03-11T15:00:00Z"];
    let found = days(&world, follower, moments).await?;
    assert_eq!(found, ["2027-03-11", "2027-03-11"]);
    let found = days(&world, chooser, ["2027-03-11T15:00:00Z"]).await?;
    assert_eq!(found, ["2027-03-12"]);
    Ok(())
}

#[test]
fn two_people_close_their_days_apart_in_memory() {
    run(two_people_in_different_zones(memory())).unwrap();
}

#[test]
fn two_people_close_their_days_apart_on_sqlite() {
    run(two_people_in_different_zones(sqlite().unwrap())).unwrap();
}

#[test]
fn midnight_moves_with_summer_time_in_memory() {
    run(midnight_moves_with_summer_time(memory())).unwrap();
}

#[test]
fn moving_west_never_takes_a_day_back_in_memory() {
    run(moving_west_never_takes_a_day_back(memory())).unwrap();
}

#[test]
fn moving_west_never_takes_a_day_back_on_sqlite() {
    run(moving_west_never_takes_a_day_back(sqlite().unwrap())).unwrap();
}

#[test]
fn the_default_moves_only_who_follows_it_in_memory() {
    run(the_default_moves_only_who_follows_it(memory())).unwrap();
}

#[test]
fn the_default_moves_only_who_follows_it_on_sqlite() {
    run(the_default_moves_only_who_follows_it(sqlite().unwrap())).unwrap();
}
