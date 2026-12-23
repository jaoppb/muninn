//! What a transfer refuses: archived accounts, unknown references, used ids and stale versions.

use muninn_accounts::application::{
    Accounts, Movements, Side, TransferReferenceRefusal, TransferRefusal, Transfers, WriteError,
};
use muninn_accounts::domain::{BankAccountId, TransferProfile};
use muninn_core::ids::IdGenerator as _;
use muninn_shared::ids::UuidV7Ids;

use super::support::{Outcome, run, user};
use super::transfer_support::{
    World, annotated, edit, memory_world, pair, request, spec, sqlite_world,
};
use super::transfers::Scene;

fn refused_for(
    result: &Result<TransferProfile, TransferRefusal>,
) -> Option<TransferReferenceRefusal> {
    match result {
        Err(TransferRefusal::Reference(refusal)) => Some(*refusal),
        _ => None,
    }
}

async fn an_archived_account_takes_no_new_transfer<R: Accounts, T: Transfers + Movements>(
    world: World<R, T>,
) -> Outcome<()> {
    let scene = Scene::new(world).await?;
    let moved = scene.register(scene.spec(100)?).await?;
    let [source, _] = scene.ends;
    let other = archived_both(&scene).await?;
    refuses_a_new_one(&scene).await?;
    refuses_a_move_onto(&scene, &moved, [source, other]).await?;
    keeps_what_it_had(&scene, &moved).await
}

/// Archives the destination and a third account, and answers the third.
async fn archived_both<R: Accounts, T: Transfers + Movements>(
    scene: &Scene<R, T>,
) -> Outcome<BankAccountId> {
    let [other, _] = pair(&scene.world, scene.ana).await?;
    scene.archive(scene.ends[1]).await?;
    scene.archive(other).await?;
    Ok(other)
}

async fn refuses_a_new_one<R: Accounts, T: Transfers + Movements>(
    scene: &Scene<R, T>,
) -> Outcome<()> {
    let new = scene.register(scene.back(1)?).await;
    let archived = TransferReferenceRefusal::ArchivedAccount(Side::Source);
    assert_eq!(refused_for(&new), Some(archived));
    Ok(())
}

async fn refuses_a_move_onto<R: Accounts, T: Transfers + Movements>(
    scene: &Scene<R, T>,
    found: &TransferProfile,
    ends: [BankAccountId; 2],
) -> Outcome<()> {
    let onto = spec(ends, 100, "2026-03-02")?;
    let onto = scene.world.transfers.amend(edit(found), onto).await;
    let archived = TransferReferenceRefusal::ArchivedAccount(Side::Destination);
    assert_eq!(refused_for(&onto), Some(archived));
    Ok(())
}

async fn keeps_what_it_had<R: Accounts, T: Transfers + Movements>(
    scene: &Scene<R, T>,
    found: &TransferProfile,
) -> Outcome<()> {
    let transfers = &scene.world.transfers;
    let amended = transfers.amend(edit(found), scene.spec(200)?).await?;
    transfers.void(edit(&amended)).await?;
    Ok(())
}

async fn accounts_and_tags_are_checked<R: Accounts, T: Transfers + Movements>(
    world: World<R, T>,
) -> Outcome<()> {
    let scene = Scene::new(world).await?;
    let [theirs, _] = pair(&scene.world, user()).await?;
    let stranger = spec([scene.ends[0], theirs], 1, "2026-03-02")?;
    let unknown = TransferReferenceRefusal::UnknownAccount(Side::Destination);
    assert_eq!(refused_for(&scene.register(stranger).await), Some(unknown));
    let foreign = scene.world.tags.active(user());
    let tagged = annotated(&scene.spec(1)?, "", &[foreign])?;
    let unknown = TransferReferenceRefusal::UnknownTag;
    assert_eq!(refused_for(&scene.register(tagged).await), Some(unknown));
    Ok(())
}

async fn an_archived_tag_stays_but_starts_no_transfer<R: Accounts, T: Transfers + Movements>(
    world: World<R, T>,
) -> Outcome<()> {
    let scene = Scene::new(world).await?;
    let tag = scene.world.tags.active(scene.ana);
    let plain = scene.spec(1)?;
    let tagged = scene.register(annotated(&plain, "rent", &[tag])?).await?;
    scene.world.tags.archive(tag);
    let kept = annotated(&plain, "rent again", &[tag])?;
    scene.world.transfers.amend(edit(&tagged), kept).await?;
    let started = scene.register(annotated(&plain, "", &[tag])?).await;
    let archived = TransferReferenceRefusal::ArchivedTag;
    assert_eq!(refused_for(&started), Some(archived));
    Ok(())
}

async fn an_id_is_used_once<R: Accounts, T: Transfers + Movements>(
    world: World<R, T>,
) -> Outcome<()> {
    let scene = Scene::new(world).await?;
    let asked = request(scene.ana, UuidV7Ids.generate());
    let transfers = &scene.world.transfers;
    transfers.register(asked, scene.spec(1)?).await?;
    let again = transfers.register(asked, scene.spec(1)?).await;
    let taken = matches!(again, Err(TransferRefusal::Write(WriteError::IdTaken)));
    assert!(taken);
    Ok(())
}

async fn a_stale_version_changes_nothing<R: Accounts, T: Transfers + Movements>(
    world: World<R, T>,
) -> Outcome<()> {
    let scene = Scene::new(world).await?;
    let moved = scene.register(scene.spec(1)?).await?;
    scene.world.transfers.void(edit(&moved)).await?;
    let stale = scene.world.transfers.void(edit(&moved)).await;
    let stale = matches!(stale, Err(TransferRefusal::Write(WriteError::Stale)));
    assert!(stale);
    Ok(())
}

macro_rules! on_both {
    ($($name:ident),+) => {
        mod memory {
            use super::*;
            $(#[test]
            fn $name() {
                run(super::$name(memory_world())).unwrap().unwrap();
            })+
        }
        mod sqlite {
            use super::*;
            $(#[test]
            fn $name() {
                run(super::$name(sqlite_world().unwrap())).unwrap().unwrap();
            })+
        }
    };
}

on_both!(
    an_archived_account_takes_no_new_transfer,
    accounts_and_tags_are_checked,
    an_archived_tag_stays_but_starts_no_transfer,
    an_id_is_used_once,
    a_stale_version_changes_nothing
);
