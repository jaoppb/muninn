//! Both transfer repositories, a fake of the tags and the two books over shared accounts.

use std::collections::HashMap;
use std::future::{Future, ready};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use muninn_accounts::adapters::Summed;
use muninn_accounts::adapters::memory::MemoryAccounts;
use muninn_accounts::adapters::memory_transfers::MemoryTransfers;
use muninn_accounts::adapters::sqlite::{SqliteAccounts, SqliteTransfers};
use muninn_accounts::application::{
    AccountBook, Accounts, Movements, Neighbours, PortError, TagStanding, TagStandings, Targets,
    TransferBook, TransferEdit, TransferRequest, Transfers,
};
use muninn_accounts::domain::{
    AccountKey, Annotation, BankAccountId, Movement as Moved, Note, Route, TagId, TagSet,
    TransferAmount, TransferDetails, TransferId, TransferKey, TransferProfile,
};
use muninn_core::calendar::Instant;
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::money::{Currency, Money};
use muninn_shared::clock::ManualClock;
use muninn_shared::ids::UuidV7Ids;

use super::support::{Directory, Ledger, Outcome, day, seen, store};

/// Tags as the `entries` slice would hold them. Clones share them.
#[derive(Debug, Clone, Default)]
pub(super) struct Tags(Arc<Mutex<HashMap<TagId, Held>>>);

#[derive(Debug, Clone, Copy)]
struct Held {
    owner: UserId,
    standing: TagStanding,
}

impl Tags {
    fn held(&self) -> MutexGuard<'_, HashMap<TagId, Held>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn active(&self, owner: UserId) -> TagId {
        let tag: TagId = UuidV7Ids.generate();
        let standing = TagStanding::Active;
        self.held().insert(tag, Held { owner, standing });
        tag
    }

    pub(super) fn archive(&self, tag: TagId) {
        let mut tags = self.held();
        tags.entry(tag)
            .and_modify(|held| held.standing = TagStanding::Archived);
    }
}

impl TagStandings for Tags {
    fn standing(
        &self,
        owner: UserId,
        tag: TagId,
    ) -> impl Future<Output = Result<Option<TagStanding>, PortError>> + Send {
        let held = self.held().get(&tag).copied();
        let found = held.filter(|held| held.owner == owner);
        ready(Ok(found.map(|held| held.standing)))
    }
}

/// The accounts and transfers of one repository pair.
pub(super) struct World<R, T> {
    pub(super) accounts: AccountBook<R, Summed<Ledger, T>, Directory>,
    pub(super) transfers: TransferBook<T, R, Tags>,
    pub(super) tags: Tags,
}

pub(super) fn world<R, T>(accounts: R, transfers: T) -> World<R, T>
where
    R: Accounts + Clone,
    T: Transfers + Movements + Clone,
{
    let clock = Arc::new(ManualClock::new(Instant::from_unix_millis(1_000)));
    let tags = Tags::default();
    let movements = Summed::new(Ledger::default(), transfers.clone());
    let targets = Targets::new(accounts.clone(), tags.clone());
    World {
        accounts: AccountBook::new(
            accounts,
            Neighbours::new(movements, Directory::default()),
            clock.clone(),
        ),
        transfers: TransferBook::new(transfers, targets, clock),
        tags,
    }
}

pub(super) fn memory_world() -> World<MemoryAccounts, MemoryTransfers> {
    world(MemoryAccounts::default(), MemoryTransfers::default())
}

pub(super) fn sqlite_world() -> Outcome<World<SqliteAccounts, SqliteTransfers>> {
    let store = store()?;
    let accounts = SqliteAccounts::new(store.clone());
    Ok(world(accounts, SqliteTransfers::new(store)))
}

pub(super) fn request(owner: UserId, transfer_id: TransferId) -> TransferRequest {
    let key = TransferKey::new(owner, transfer_id);
    TransferRequest::new(key, UuidV7Ids.generate())
}

pub(super) fn edit(found: &TransferProfile) -> TransferEdit {
    let key = found.key();
    TransferEdit::new(request(key.owner(), key.transfer_id()), found.version())
}

/// What a transfer in BRL says, without note or tags.
pub(super) fn spec(
    ends: [BankAccountId; 2],
    minor_units: i64,
    date: &str,
) -> Outcome<TransferDetails> {
    let [source, destination] = ends;
    let amount = TransferAmount::new(Money::new(minor_units, Currency::BRL))?;
    let movement = Moved::new(Route::new(source, destination)?, amount, day(date)?);
    Ok(TransferDetails::new(movement, Annotation::default()))
}

/// `details` with `note` and `tags`.
pub(super) fn annotated(
    details: &TransferDetails,
    note: &str,
    tags: &[TagId],
) -> Outcome<TransferDetails> {
    let annotation = Annotation::new(Note::parse(note)?, TagSet::new(tags.iter().copied())?);
    Ok(TransferDetails::new(*details.movement(), annotation))
}

/// Two accounts of `owner`, each with 10.00 on 2026-03-01.
pub(super) async fn pair<R: Accounts, T: Transfers + Movements>(
    world: &World<R, T>,
    owner: UserId,
) -> Outcome<[BankAccountId; 2]> {
    let ids = [UuidV7Ids.generate(), UuidV7Ids.generate()];
    for account_id in ids {
        let details = super::support::details("Conta")?;
        let request = super::support::request(owner, account_id);
        world.accounts.open(request, details).await?;
    }
    Ok(ids)
}

pub(super) async fn balance<R: Accounts, T: Transfers + Movements>(
    world: &World<R, T>,
    owner: UserId,
    account: BankAccountId,
) -> Outcome<i64> {
    let found = world
        .accounts
        .get(seen(AccountKey::new(owner, account)))
        .await?;
    Ok(found.balance().minor_units())
}
