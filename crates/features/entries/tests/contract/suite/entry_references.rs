//! What an expense may point at, on both repositories.

use muninn_core::event_store::StreamVersion;
use muninn_core::ids::IdGenerator as _;
use muninn_core::ids::UserId;
use muninn_core::money::Currency;
use muninn_entries::application::{
    AccountFlows, AccountStanding, EntryRefusal, EntryRepository, ItemBook, ItemEdit,
    ItemRepository, ItemRequest, Reference, ReferenceRefusal,
};
use muninn_entries::domain::{EntryProfile, ExpenseKind, ItemKey, ItemKind, PlaceKind, TagKind};
use muninn_shared::ids::UuidV7Ids;

use super::entry_behaviours::{edit, entry_contract};
use super::entry_support::{Person, World, memory, spent, sqlite};
use super::support::{Outcome, ensure, run};

fn refused(
    result: &Result<EntryProfile<ExpenseKind>, EntryRefusal>,
    wanted: ReferenceRefusal,
) -> Outcome<()> {
    let held = matches!(result, Err(EntryRefusal::Reference(refusal)) if *refusal == wanted);
    ensure!(held, "the reference was not refused")
}

async fn archive<R: ItemRepository>(
    items: &ItemBook<R>,
    owner: UserId,
    item_id: <R::Kind as ItemKind>::ItemId,
) -> Outcome<()> {
    let request = ItemRequest::new(ItemKey::new(owner, item_id), UuidV7Ids.generate());
    let edit = ItemEdit::new(request, StreamVersion::FIRST);
    items.archive(edit).await?;
    Ok(())
}

/// `ana` pointing at what is `bia`'s, or nobody's.
fn strangers(ana: Person, bia: Person) -> [(Person, Reference); 5] {
    let account = Person {
        account: bia.account,
        ..ana
    };
    let place = |place| Person { place, ..ana };
    let tag = |tag| Person { tag, ..ana };
    [
        (account, Reference::Account),
        (place(bia.place), Reference::Counterparty),
        (tag(bia.tag), Reference::Tag),
        (place(UuidV7Ids.generate()), Reference::Counterparty),
        (tag(UuidV7Ids.generate()), Reference::Tag),
    ]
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
    let cases = strangers(ana, bia);
    for (person, reference) in cases {
        let result = world
            .register(person, spent(person, 1, "2026-02-01")?)
            .await;
        refused(&result, ReferenceRefusal::Unknown(reference))?;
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
    archive(&world.places, ana.owner, ana.place).await?;
    archive(&world.tags, tagged.owner, tagged.tag).await?;
    let standing = AccountStanding::open(Currency::BRL).archived();
    world.accounts.set(closed, standing);
    let cases = [
        (ana, Reference::Counterparty),
        (tagged, Reference::Tag),
        (closed, Reference::Account),
    ];
    for (person, reference) in cases {
        let result = world
            .register(person, spent(person, 1, "2026-02-01")?)
            .await;
        refused(&result, ReferenceRefusal::Archived(reference))?;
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
    archive(&world.places, ana.owner, ana.place).await?;
    archive(&world.tags, ana.owner, ana.tag).await?;
    let standing = AccountStanding::open(Currency::BRL).archived();
    world.accounts.set(ana, standing);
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
    archive(&world.places, other.owner, other.place).await?;
    let result = world
        .expenses
        .amend(edit(&first), spent(other, 10, "2026-02-01")?)
        .await;
    refused(&result, ReferenceRefusal::Archived(Reference::Counterparty))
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
    world.accounts.set(ana, dollars);
    let result = world.register(ana, spent(ana, 10, "2026-02-01")?).await;
    refused(&result, ReferenceRefusal::Currency)
}

entry_contract!(
    another_persons_records_read_as_missing
    an_archived_record_cannot_be_started_on
    what_an_expense_already_uses_stays_after_archiving
    an_amendment_cannot_move_to_an_archived_record
    the_value_is_in_the_accounts_currency
);
