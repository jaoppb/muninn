//! What an expense may point at, on both repositories.

use muninn_core::money::Currency;
use muninn_entries::application::{
    AccountFlows, AccountStanding, EntryRefusal, EntryRepository, ItemEdit, ItemRepository,
    ItemRequest, Reference, ReferenceRefusal,
};
use muninn_entries::domain::{
    EntryProfile, ExpenseKind, ItemKey, PlaceId, PlaceKind, TagId, TagKind,
};
use muninn_shared::ids::UuidV7Ids;
use muninn_core::ids::IdGenerator as _;
use muninn_core::event_store::StreamVersion;

use super::entry_behaviours::{edit, entry_contract};
use super::entry_support::{Person, World, memory, spent, sqlite};
use super::support::{Outcome, ensure, run};

fn refused(
    result: Result<EntryProfile<ExpenseKind>, EntryRefusal>,
    wanted: ReferenceRefusal,
) -> Outcome<()> {
    let held = matches!(result, Err(EntryRefusal::Reference(refusal)) if refusal == wanted);
    ensure!(held, "the reference was not refused")
}

async fn archive_place<R, P, T, F>(world: &World<R, P, T, F>, person: Person) -> Outcome<()>
where
    P: ItemRepository<Kind = PlaceKind>,
{
    let key = ItemKey::new(person.owner, person.place);
    let request = ItemRequest::new(key, UuidV7Ids.generate());
    let edit = ItemEdit::new(request, StreamVersion::FIRST);
    world.places.archive(edit).await?;
    Ok(())
}

async fn archive_tag<R, P, T, F>(world: &World<R, P, T, F>, person: Person) -> Outcome<()>
where
    T: ItemRepository<Kind = TagKind>,
{
    let key = ItemKey::new(person.owner, person.tag);
    let request = ItemRequest::new(key, UuidV7Ids.generate());
    let edit = ItemEdit::new(request, StreamVersion::FIRST);
    world.tags.archive(edit).await?;
    Ok(())
}

async fn another_persons_records_read_as_missing<R, P, T, F>(
    world: World<R, P, T, F>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    let ana = world.person().await?;
    let bia = world.person().await?;
    let cases = [
        (Person { account: bia.account, ..ana }, Reference::Account),
        (Person { place: bia.place, ..ana }, Reference::Counterparty),
        (Person { tag: bia.tag, ..ana }, Reference::Tag),
        (Person { place: PlaceId::from(UuidV7Ids.next_uuid()), ..ana }, Reference::Counterparty),
        (Person { tag: TagId::from(UuidV7Ids.next_uuid()), ..ana }, Reference::Tag),
    ];
    for (person, reference) in cases {
        let result = world.register(person, spent(person, 1, "2026-02-01")?).await;
        refused(result, ReferenceRefusal::Unknown(reference))?;
    }
    Ok(())
}

async fn an_archived_record_cannot_be_started_on<R, P, T, F>(
    world: World<R, P, T, F>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    let ana = world.person().await?;
    let tagged = world.person().await?;
    let closed = world.person().await?;
    archive_place(&world, ana).await?;
    archive_tag(&world, tagged).await?;
    let standing = AccountStanding::open(Currency::BRL).archived();
    world.accounts.set(closed.owner, closed.account, standing);
    let cases = [
        (ana, Reference::Counterparty),
        (tagged, Reference::Tag),
        (closed, Reference::Account),
    ];
    for (person, reference) in cases {
        let result = world.register(person, spent(person, 1, "2026-02-01")?).await;
        refused(result, ReferenceRefusal::Archived(reference))?;
    }
    Ok(())
}

async fn what_an_expense_already_uses_stays_after_archiving<R, P, T, F>(
    world: World<R, P, T, F>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    let ana = world.person().await?;
    let first = world.register(ana, spent(ana, 10, "2026-02-01")?).await?;
    archive_place(&world, ana).await?;
    archive_tag(&world, ana).await?;
    let standing = AccountStanding::open(Currency::BRL).archived();
    world.accounts.set(ana.owner, ana.account, standing);
    let changed = spent(ana, 20, "2026-02-01")?;
    let amended = world.expenses.amend(edit(&first), changed).await?;
    world.expenses.void(edit(&amended)).await?;
    ensure!(world.moved(ana).await? == 0, "still counted")
}

async fn an_amendment_cannot_move_to_an_archived_record<R, P, T, F>(
    world: World<R, P, T, F>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    let ana = world.person().await?;
    let first = world.register(ana, spent(ana, 10, "2026-02-01")?).await?;
    let other = Person {
        place: world.place(ana.owner).await?,
        ..ana
    };
    archive_place(&world, other).await?;
    let result = world
        .expenses
        .amend(edit(&first), spent(other, 10, "2026-02-01")?)
        .await;
    refused(result, ReferenceRefusal::Archived(Reference::Counterparty))
}

async fn the_value_is_in_the_accounts_currency<R, P, T, F>(world: World<R, P, T, F>) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    let ana = world.person().await?;
    let dollars = AccountStanding::open("USD".parse()?);
    world.accounts.set(ana.owner, ana.account, dollars);
    let result = world.register(ana, spent(ana, 10, "2026-02-01")?).await;
    refused(result, ReferenceRefusal::Currency)
}

entry_contract!(
    another_persons_records_read_as_missing
    an_archived_record_cannot_be_started_on
    what_an_expense_already_uses_stays_after_archiving
    an_amendment_cannot_move_to_an_archived_record
    the_value_is_in_the_accounts_currency
);
