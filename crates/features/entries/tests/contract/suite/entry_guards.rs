//! What an entry relies on is still as it was seen when the entry is written, on both
//! repositories.

use muninn_core::event_store::{Guard, StreamRef, StreamVersion};
use muninn_core::money::Currency;
use muninn_entries::application::{
    AccountFlows, AccountStanding, EntryRefusal, EntryRepository, ItemRepository, Reference,
    ReferenceRefusal, WriteError,
};
use muninn_entries::domain::{EntryKind, EntryProfile, Item, TagKind};

use super::entry_behaviours::{edit, entry_contract};
use super::entry_support::{Person, World, memory, memory_incomes, spent, sqlite, sqlite_incomes};
use super::support::{Outcome, ensure, run};

/// The account of `person`, open and seen while the stream of the person's tag, which stands
/// for the account's, was at `version`. The tag is created once, so only the first is current.
fn seen_at(person: Person, version: u64) -> Outcome<AccountStanding> {
    let stream = StreamRef::<Item<TagKind>>::new(person.owner, person.tag);
    let version = StreamVersion::new(version.try_into()?);
    let open = AccountStanding::open(Currency::BRL);
    Ok(open.seen_at(Guard::held_at(stream, version)))
}

fn moved<K: EntryKind>(result: &Result<EntryProfile<K>, EntryRefusal>) -> bool {
    matches!(result, Err(EntryRefusal::Write(WriteError::Moved)))
}

async fn an_entry_is_written_while_its_account_is_as_it_was_seen<R, P, T, F>(
    world: World<R, P, T, F>,
) -> Outcome<()>
where
    R: EntryRepository,
    R::Kind: EntryKind<Counterparty = P::Kind>,
    P: ItemRepository,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    let ana = world.person().await?;
    world.accounts.set(ana, seen_at(ana, 1)?);
    world.register(ana, spent(ana, 10, "2026-02-01")?).await?;
    ensure!(world.moved(ana).await? != 0, "the entry was not written")
}

async fn an_account_that_changed_since_it_was_seen_leaves_nothing_written<R, P, T, F>(
    world: World<R, P, T, F>,
) -> Outcome<()>
where
    R: EntryRepository,
    R::Kind: EntryKind<Counterparty = P::Kind>,
    P: ItemRepository,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    let ana = world.person().await?;
    world.accounts.set(ana, seen_at(ana, 2)?);
    let result = world.register(ana, spent(ana, 10, "2026-02-01")?).await;
    ensure!(moved(&result), "a changed account was relied on")?;
    ensure!(world.moved(ana).await? == 0, "the entry was written")
}

async fn an_account_archived_before_the_write_refuses_the_entry<R, P, T, F>(
    world: World<R, P, T, F>,
) -> Outcome<()>
where
    R: EntryRepository,
    R::Kind: EntryKind<Counterparty = P::Kind>,
    P: ItemRepository,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    let ana = world.person().await?;
    world.accounts.set(ana, seen_at(ana, 2)?);
    let archived = AccountStanding::open(Currency::BRL).archived();
    world.accounts.turning(ana, archived);
    let result = world.register(ana, spent(ana, 10, "2026-02-01")?).await;
    let wanted = ReferenceRefusal::Archived(Reference::Account);
    let held = matches!(&result, Err(EntryRefusal::Reference(refusal)) if *refusal == wanted);
    ensure!(held, "the archived account was not the answer")?;
    ensure!(world.moved(ana).await? == 0, "the entry was written")
}

async fn an_amendment_relies_on_the_account_it_moves_to<R, P, T, F>(
    world: World<R, P, T, F>,
) -> Outcome<()>
where
    R: EntryRepository,
    R::Kind: EntryKind<Counterparty = P::Kind>,
    P: ItemRepository,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    let ana = world.person().await?;
    let first = world.register(ana, spent(ana, 10, "2026-02-01")?).await?;
    let other = world.with_another_account(ana);
    world.accounts.set(other, seen_at(other, 2)?);
    let changed = spent(other, 10, "2026-02-01")?;
    let result = world.entries.amend(edit(&first), changed).await;
    ensure!(moved(&result), "a changed account was relied on")?;
    ensure!(world.moved(other).await? == 0, "the entry moved")
}

entry_contract!(
    an_entry_is_written_while_its_account_is_as_it_was_seen
    an_account_that_changed_since_it_was_seen_leaves_nothing_written
    an_account_archived_before_the_write_refuses_the_entry
    an_amendment_relies_on_the_account_it_moves_to
);
