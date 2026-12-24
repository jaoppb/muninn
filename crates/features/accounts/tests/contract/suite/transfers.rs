//! Registering, amending and voiding transfers, and what they do to the balances.

use muninn_accounts::adapters::sqlite::{SqliteAccounts, SqliteTransfers};
use muninn_accounts::application::{
    Accounts, Criteria, Edit, Movements, TransferQuery, TransferRefusal, Transfers,
};
use muninn_accounts::domain::{
    AccountKey, BankAccountId, Opening, TransferDetails, TransferError, TransferProfile,
    TransferState,
};
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::money::{Currency, Money};
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::read_models::Selection;

use super::support::{Outcome, day, run, seen, store, user};
use super::transfer_support::{
    World, annotated, balance, edit, memory_world, pair, request, spec, sqlite_world, world,
};

/// A person with two accounts in one world.
pub(super) struct Scene<R, T> {
    pub(super) world: World<R, T>,
    pub(super) ana: UserId,
    pub(super) ends: [BankAccountId; 2],
}

impl<R: Accounts, T: Transfers + Movements> Scene<R, T> {
    pub(super) async fn new(world: World<R, T>) -> Outcome<Self> {
        let ana = user();
        let ends = pair(&world, ana).await?;
        Ok(Self { world, ana, ends })
    }

    pub(super) async fn register(
        &self,
        details: TransferDetails,
    ) -> Result<TransferProfile, TransferRefusal> {
        let asked = request(self.ana, UuidV7Ids.generate());
        self.world.transfers.register(asked, details).await
    }

    /// The balances of the source and the destination.
    pub(super) async fn balances(&self) -> Outcome<[i64; 2]> {
        let [source, destination] = self.ends;
        let held = balance(&self.world, self.ana, source).await?;
        let other = balance(&self.world, self.ana, destination).await?;
        Ok([held, other])
    }

    async fn edit_of(&self, account: BankAccountId) -> Outcome<Edit> {
        let key = AccountKey::new(self.ana, account);
        let found = self.world.accounts.get(seen(key)).await?;
        let request = super::support::request(self.ana, account);
        Ok(Edit::new(request, found.profile().version()))
    }

    pub(super) async fn archive(&self, account: BankAccountId) -> Outcome<()> {
        let seen = self.edit_of(account).await?;
        self.world.accounts.archive(seen).await?;
        Ok(())
    }

    pub(super) fn spec(&self, minor_units: i64) -> Outcome<TransferDetails> {
        spec(self.ends, minor_units, "2026-03-02")
    }

    pub(super) fn back(&self, minor_units: i64) -> Outcome<TransferDetails> {
        let [source, destination] = self.ends;
        spec([destination, source], minor_units, "2026-03-02")
    }
}

async fn balances_follow<R: Accounts, T: Transfers + Movements>(world: World<R, T>) -> Outcome<()> {
    let scene = Scene::new(world).await?;
    let moved = scene.register(scene.spec(300)?).await?;
    let registered = scene.balances().await?;
    let amended = turned(&scene, &moved).await?;
    let found = [registered, scene.balances().await?];
    assert_eq!(found, [[700, 1_300], [1_050, 950]]);
    and_then_is_voided(&scene, &amended).await
}

async fn and_then_is_voided<R: Accounts, T: Transfers + Movements>(
    scene: &Scene<R, T>,
    found: &TransferProfile,
) -> Outcome<()> {
    repeats_nothing(scene, found).await?;
    voids_once(scene, found).await
}

async fn turned<R: Accounts, T: Transfers + Movements>(
    scene: &Scene<R, T>,
    found: &TransferProfile,
) -> Outcome<TransferProfile> {
    let turned = scene.back(50)?;
    Ok(scene.world.transfers.amend(edit(found), turned).await?)
}

async fn repeats_nothing<R: Accounts, T: Transfers + Movements>(
    scene: &Scene<R, T>,
    found: &TransferProfile,
) -> Outcome<()> {
    let same = scene.world.transfers.amend(edit(found), scene.back(50)?);
    assert_eq!(same.await?.version(), found.version());
    Ok(())
}

async fn voids_once<R: Accounts, T: Transfers + Movements>(
    scene: &Scene<R, T>,
    found: &TransferProfile,
) -> Outcome<()> {
    let voided = scene.world.transfers.void(edit(found)).await?;
    assert_eq!(voided.transfer().state(), TransferState::Voided);
    assert_eq!(scene.balances().await?, [1_000, 1_000]);
    refuses_a_second_void(scene, &voided).await
}

async fn refuses_a_second_void<R: Accounts, T: Transfers + Movements>(
    scene: &Scene<R, T>,
    voided: &TransferProfile,
) -> Outcome<()> {
    let again = scene.world.transfers.void(edit(voided)).await;
    let refused = matches!(again, Err(TransferRefusal::State(TransferError::Voided)));
    assert!(refused);
    Ok(())
}

async fn a_side_counts_from_its_opening<R: Accounts, T: Transfers + Movements>(
    world: World<R, T>,
) -> Outcome<()> {
    let scene = Scene::new(world).await?;
    let [source, destination] = scene.ends;
    let seen = scene.edit_of(destination).await?;
    let later = Opening::new(Money::new(1_000, Currency::BRL), day("2026-03-10")?);
    scene.world.accounts.correct_opening(seen, later).await?;
    let early = spec([source, destination], 300, "2026-03-05")?;
    scene.register(early).await?;
    assert_eq!(scene.balances().await?, [700, 1_000]);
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

on_both!(balances_follow, a_side_counts_from_its_opening);

/// A transfer with a note and a tag, voided, and a plain one that counts.
async fn history<R: Accounts, T: Transfers + Movements>(scene: &Scene<R, T>) -> Outcome<()> {
    let tag = scene.world.tags.active(scene.ana);
    let details = annotated(&scene.spec(300)?, "rent", &[tag])?;
    let moved = scene.register(details).await?;
    scene.register(scene.spec(300)?).await?;
    scene.world.transfers.void(edit(&moved)).await?;
    Ok(())
}

#[test]
fn a_rebuild_gives_the_same_transfers_and_balances() {
    let store = store().unwrap();
    let accounts = SqliteAccounts::new(store.clone());
    let world = world(accounts, SqliteTransfers::new(store.clone()));
    run(async {
        let scene = Scene::new(world).await.unwrap();
        history(&scene).await.unwrap();
        let query = TransferQuery::new(scene.ana, Criteria::default());
        let before = scene.world.transfers.list(query.clone()).await.unwrap();
        store.rebuild(&Selection::All).await.unwrap();
        let after = scene.world.transfers.list(query).await.unwrap();
        assert_eq!(after, before);
        assert_eq!(scene.balances().await.unwrap(), [700, 1_300]);
    })
    .unwrap();
}
