//! Expenses charged on a card, on both repositories: what they move, what a closed statement
//! refuses and what may pay.

use muninn_core::ids::IdGenerator as _;
use muninn_core::money::{Currency, Money};
use muninn_entries::adapters::sqlite::SqliteCardCharges;
use muninn_entries::application::{
    AccountFlows, CardCharges, CardQuery, CardStanding, EntryRefusal, EntryRepository,
    ItemRepository, Reference, ReferenceRefusal,
};
use muninn_entries::domain::{
    Amount, CardId, Description, EntryDetails, EntryProfile, ExpenseKind, PaymentMethod, PlaceId,
    Posting, TagId, TagKind, TagSet,
};
use muninn_shared::ids::UuidV7Ids;

use super::entry_behaviours::edit;
use super::entry_support::{Person, World, memory, sqlite_over, store};
use super::support::{Outcome, ensure, run, user};

/// The day the open statement of the test card starts: purchases before it are closed.
const OPEN_FROM: &str = "2026-02-10";

/// A person with a card whose statements close on [`OPEN_FROM`].
#[derive(Clone, Copy)]
struct Carded {
    person: Person,
    card: CardId,
}

/// `value` BRL on `date`, charged on `card`, at the person's place with their tag.
fn charged(holder: Carded, value: i64, date: &str) -> Outcome<EntryDetails<ExpenseKind>> {
    let amount = Amount::new(Money::new(value, Currency::BRL))?;
    let posting = Posting::new(amount, date.parse()?, holder.card);
    let place = PlaceId::from(holder.person.counterparty);
    let tags = TagSet::new([holder.person.tag])?;
    Ok(EntryDetails::new(
        posting,
        Description::new(place).tagged(tags),
    ))
}

fn on_account(holder: Carded, value: i64, date: &str) -> Outcome<EntryDetails<ExpenseKind>> {
    super::entry_support::spent(holder.person, value, date)
}

fn closed(result: &Result<EntryProfile<ExpenseKind>, EntryRefusal>) -> bool {
    matches!(result, Err(EntryRefusal::StatementClosed))
}

/// The world, the sum of its charges and a person with a card.
struct Desk<R, P, T, F, C> {
    world: World<R, P, T, F>,
    charges: C,
}

impl<R, P, T, F, C> Desk<R, P, T, F, C>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = muninn_entries::domain::PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
    C: CardCharges,
{
    async fn holder(&self) -> Outcome<Carded> {
        let person = self.world.person().await?;
        let card: CardId = UuidV7Ids.generate();
        let standing = CardStanding::open(Currency::BRL);
        self.world
            .accounts
            .card(person.owner, card, standing, OPEN_FROM);
        Ok(Carded { person, card })
    }

    async fn spent_on(&self, holder: Carded) -> Outcome<i64> {
        let query = CardQuery::new(holder.person.owner, holder.card, Currency::BRL);
        Ok(self.charges.charged(query).await?.minor_units())
    }
}

async fn a_card_expense_moves_no_account_and_uses_the_card<R, P, T, F, C>(
    desk: Desk<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = muninn_entries::domain::PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
    C: CardCharges,
{
    let ana = desk.holder().await?;
    let first = desk
        .world
        .register(ana.person, charged(ana, 1_000, "2026-03-01")?)
        .await?;
    ensure!(desk.world.entries.get(first.key()).await? == first, "read")?;
    ensure!(desk.world.moved(ana.person).await? == 0, "balance moved")?;
    ensure!(desk.spent_on(ana).await? == 1_000, "registered")?;
    let amended = charged(ana, 300, "2099-01-01")?;
    let amended = desk.world.entries.amend(edit(&first), amended).await?;
    ensure!(desk.spent_on(ana).await? == 300, "amended")?;
    desk.world.entries.void(edit(&amended)).await?;
    ensure!(desk.spent_on(ana).await? == 0, "voided")
}

async fn an_amendment_moves_a_purchase_between_account_and_card<R, P, T, F, C>(
    desk: Desk<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = muninn_entries::domain::PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
    C: CardCharges,
{
    let ana = desk.holder().await?;
    let first = desk
        .world
        .register(ana.person, on_account(ana, 800, "2026-03-01")?)
        .await?;
    let card = charged(ana, 800, "2026-03-01")?;
    let moved = desk.world.entries.amend(edit(&first), card).await?;
    ensure!(desk.world.moved(ana.person).await? == 0, "still on account")?;
    ensure!(desk.spent_on(ana).await? == 800, "not on card")?;
    let back = on_account(ana, 800, "2026-03-01")?;
    desk.world.entries.amend(edit(&moved), back).await?;
    ensure!(desk.spent_on(ana).await? == 0, "still on card")
}

async fn a_closed_statement_takes_late_entries_but_keeps_its_money<R, P, T, F, C>(
    desk: Desk<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = muninn_entries::domain::PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
    C: CardCharges,
{
    let ana = desk.holder().await?;
    let late = desk
        .world
        .register(ana.person, charged(ana, 1_000, "2026-02-09")?)
        .await?;
    let attempts = [
        charged(ana, 999, "2026-02-09")?,
        charged(ana, 1_000, "2026-02-08")?,
        charged(ana, 1_000, "2026-03-01")?,
        on_account(ana, 1_000, "2026-02-09")?,
    ];
    for attempt in attempts {
        let result = desk.world.entries.amend(edit(&late), attempt).await;
        ensure!(closed(&result), "money moved on a closed statement")?;
    }
    let voided = desk.world.entries.void(edit(&late)).await;
    ensure!(closed(&voided), "voided on a closed statement")?;
    let other = desk.world.tag(ana.person.owner).await?;
    let retagged = retagged(ana, other, 1_000, "2026-02-09")?;
    desk.world.entries.amend(edit(&late), retagged).await?;
    ensure!(desk.spent_on(ana).await? == 1_000, "changed")
}

fn retagged(
    holder: Carded,
    tag: TagId,
    value: i64,
    date: &str,
) -> Outcome<EntryDetails<ExpenseKind>> {
    let person = Person {
        tag,
        ..holder.person
    };
    charged(Carded { person, ..holder }, value, date)
}

async fn a_purchase_cannot_be_moved_into_a_closed_statement<R, P, T, F, C>(
    desk: Desk<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = muninn_entries::domain::PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
    C: CardCharges,
{
    let ana = desk.holder().await?;
    let open = desk
        .world
        .register(ana.person, charged(ana, 10, "2026-02-10")?)
        .await?;
    let paid = desk
        .world
        .register(ana.person, on_account(ana, 10, "2026-02-01")?)
        .await?;
    let into = charged(ana, 10, "2026-02-09")?;
    let results = [
        desk.world.entries.amend(edit(&open), into.clone()).await,
        desk.world.entries.amend(edit(&paid), into).await,
    ];
    ensure!(results.iter().all(closed), "moved into a closed statement")
}

async fn what_pays_must_be_the_persons_open_card_in_its_currency<R, P, T, F, C>(
    desk: Desk<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = muninn_entries::domain::PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
    C: CardCharges,
{
    let ana = desk.holder().await?;
    let stranger = Carded {
        card: desk.holder().await?.card,
        ..ana
    };
    let missing = Carded {
        card: UuidV7Ids.generate(),
        ..ana
    };
    for holder in [stranger, missing] {
        let details = charged(holder, 10, "2026-03-01")?;
        let result = desk.world.register(ana.person, details).await;
        refused(&result, ReferenceRefusal::Unknown(Reference::Card))?;
    }
    let kept = desk
        .world
        .register(ana.person, charged(ana, 10, "2026-03-01")?)
        .await?;
    let archived = CardStanding::open(Currency::BRL).archived();
    desk.world
        .accounts
        .card(ana.person.owner, ana.card, archived, OPEN_FROM);
    let again = charged(ana, 10, "2026-03-02")?;
    desk.world.entries.amend(edit(&kept), again.clone()).await?;
    let result = desk.world.register(ana.person, again.clone()).await;
    refused(&result, ReferenceRefusal::Archived(Reference::Card))?;
    let foreign = CardStanding::open("USD".parse()?);
    desk.world
        .accounts
        .card(ana.person.owner, ana.card, foreign, OPEN_FROM);
    let result = desk.world.register(ana.person, again).await;
    refused(&result, ReferenceRefusal::Currency)
}

fn refused(
    result: &Result<EntryProfile<ExpenseKind>, EntryRefusal>,
    wanted: ReferenceRefusal,
) -> Outcome<()> {
    let held = matches!(result, Err(EntryRefusal::Reference(found)) if *found == wanted);
    ensure!(held, "the card was not refused")
}

async fn each_person_is_charged_their_own<R, P, T, F, C>(desk: Desk<R, P, T, F, C>) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = muninn_entries::domain::PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
    C: CardCharges,
{
    let ana = desk.holder().await?;
    desk.world
        .register(ana.person, charged(ana, 10, "2026-03-01")?)
        .await?;
    let spying = Carded {
        person: Person {
            owner: user(),
            ..ana.person
        },
        ..ana
    };
    ensure!(desk.spent_on(spying).await? == 0, "saw another's charges")
}

#[test]
fn a_card_purchase_names_no_method() {
    let holder = Carded {
        person: Person {
            owner: user(),
            account: UuidV7Ids.generate(),
            counterparty: muninn_core::Uuid::nil(),
            tag: UuidV7Ids.generate(),
        },
        card: UuidV7Ids.generate(),
    };
    let details = charged(holder, 10, "2026-03-01").unwrap();
    let description = details.description().clone();
    let paid = description.paid_with(Some(PaymentMethod::Pix)).unwrap();
    let both = EntryDetails::new(*details.posting(), paid);
    assert!(both.consistent().is_err());
    assert!(details.consistent().is_ok());
}

macro_rules! contract {
    ($($behaviour:ident)+) => {
        mod in_memory {
            use super::*;
            $(#[test]
            fn $behaviour() {
                let world = memory();
                let charges = world.flows.clone();
                run(super::$behaviour(Desk { world, charges })).unwrap().unwrap();
            })+
        }
        mod on_sqlite {
            use super::*;
            $(#[test]
            fn $behaviour() {
                let store = store().unwrap();
                let desk = Desk {
                    world: sqlite_over(&store),
                    charges: SqliteCardCharges::new(store.clone()),
                };
                run(super::$behaviour(desk)).unwrap().unwrap();
            })+
        }
    };
}

contract!(
    a_card_expense_moves_no_account_and_uses_the_card
    an_amendment_moves_a_purchase_between_account_and_card
    a_closed_statement_takes_late_entries_but_keeps_its_money
    a_purchase_cannot_be_moved_into_a_closed_statement
    what_pays_must_be_the_persons_open_card_in_its_currency
    each_person_is_charged_their_own
);
