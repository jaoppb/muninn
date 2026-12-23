//! The list kept to accounts and cards, on both listings.

use muninn_core::ids::IdGenerator as _;
use muninn_core::money::{Currency, Money};
use muninn_entries::adapters::memory_entries::MemoryIncomes;
use muninn_entries::adapters::memory_listing::MemoryListing;
use muninn_entries::adapters::sqlite::SqliteListing;
use muninn_entries::application::{
    Among, CardStanding, Criteria, EntryListing, EntryQuery, EntryRepository, ItemRepository,
    Selection,
};
use muninn_entries::domain::{
    AccountId, Amount, CardId, Description, EntryDetails, EntryId, ExpenseKind, PlaceId, PlaceKind,
    Posting, TagKind,
};
use muninn_shared::ids::UuidV7Ids;

use super::entry_support::{Person, World, memory, spent, sqlite_over, store};
use super::support::{Outcome, ensure, run};

async fn listed<L: EntryListing>(
    listing: &L,
    person: Person,
    among: Among,
) -> Outcome<Vec<EntryId>> {
    let criteria = Criteria::new(Selection::default()).among(among);
    let found = listing
        .list(EntryQuery::new(person.owner, criteria))
        .await?;
    Ok(found.iter().map(|one| one.position().entry_id()).collect())
}

fn charge(person: Person, card: CardId) -> Outcome<EntryDetails<ExpenseKind>> {
    let amount = Amount::new(Money::new(1, Currency::BRL))?;
    let posting = Posting::new(amount, "2026-02-01".parse()?, card);
    let place = PlaceId::from(person.counterparty);
    Ok(EntryDetails::new(posting, Description::new(place)))
}

async fn lists_by_what_paid<R, P, T, F, L>(world: World<R, P, T, F>, listing: L) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: muninn_entries::application::AccountFlows,
    L: EntryListing,
{
    let person = world.person().await?;
    let card: CardId = UuidV7Ids.generate();
    let standing = CardStanding::open(Currency::BRL);
    world
        .accounts
        .card(person.owner, card, standing, "2000-01-01");
    let on_account = world
        .register(person, spent(person, 1, "2026-01-01")?)
        .await?;
    let on_card = world.register(person, charge(person, card)?).await?;
    let (first, second) = (on_account.key().entry_id(), on_card.key().entry_id());
    let by_card = Among::default().charged_to([card]);
    ensure!(listed(&listing, person, by_card).await? == [second], "card")?;
    let by_account = Among::new([person.account], []);
    ensure!(
        listed(&listing, person, by_account).await? == [first],
        "account"
    )?;
    let either = Among::new([person.account], []).charged_to([card]);
    ensure!(
        listed(&listing, person, either).await? == [second, first],
        "either"
    )?;
    let other: AccountId = UuidV7Ids.generate();
    let none = Among::new([other], []);
    ensure!(listed(&listing, person, none).await?.is_empty(), "none")
}

#[test]
fn the_list_keeps_to_what_paid_in_memory() {
    let world = memory();
    let listing = MemoryListing::new(world.flows.clone(), MemoryIncomes::default());
    run(lists_by_what_paid(world, listing)).unwrap().unwrap();
}

#[test]
fn the_list_keeps_to_what_paid_on_sqlite() {
    let store = store().unwrap();
    let listing = SqliteListing::new(store.clone());
    run(lists_by_what_paid(sqlite_over(&store), listing))
        .unwrap()
        .unwrap();
}
