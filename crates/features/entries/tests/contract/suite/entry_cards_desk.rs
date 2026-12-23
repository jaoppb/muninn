//! A person with a card, and what the card tests ask of their entries.

use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::money::{Currency, Money};
use muninn_entries::application::{
    AccountFlows, CardCharges, CardQuery, CardStanding, EntryRefusal, EntryRepository,
    ItemRepository,
};
use muninn_entries::domain::{
    Amount, CardId, Description, EntryDetails, EntryProfile, ExpenseKind, PlaceId, PlaceKind,
    Posting, TagKind, TagSet,
};
use muninn_shared::ids::UuidV7Ids;

use super::entry_behaviours::edit;
use super::entry_support::{Person, World};
use super::support::{Outcome, ensure};

/// A person with a card.
#[derive(Clone, Copy)]
pub(super) struct Carded {
    pub(super) person: Person,
    pub(super) card: CardId,
}

/// `value` BRL on `date`, charged on `card`, at the person's place with their tag.
pub(super) fn charged(
    holder: Carded,
    value: i64,
    date: &str,
) -> Outcome<EntryDetails<ExpenseKind>> {
    let amount = Amount::new(Money::new(value, Currency::BRL))?;
    let posting = Posting::new(amount, date.parse()?, holder.card);
    let place = PlaceId::from(holder.person.counterparty);
    let tags = TagSet::new([holder.person.tag])?;
    Ok(EntryDetails::new(
        posting,
        Description::new(place).tagged(tags),
    ))
}

pub(super) fn on_account(
    holder: Carded,
    value: i64,
    date: &str,
) -> Outcome<EntryDetails<ExpenseKind>> {
    super::entry_support::spent(holder.person, value, date)
}

pub(super) fn closed(result: &Result<EntryProfile<ExpenseKind>, EntryRefusal>) -> bool {
    matches!(result, Err(EntryRefusal::StatementClosed))
}

pub(super) fn key(owner: UserId, card: CardId) -> CardQuery {
    CardQuery::new(owner, card, Currency::BRL)
}

/// The world, the sum of its charges and a person with a card.
pub(super) struct Desk<R, P, T, F, C> {
    pub(super) world: World<R, P, T, F>,
    charges: C,
}

impl<R, P, T, F, C> Desk<R, P, T, F, C>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
    C: CardCharges,
{
    pub(super) const fn new(world: World<R, P, T, F>, charges: C) -> Self {
        Self { world, charges }
    }

    pub(super) async fn holder(&self) -> Outcome<Carded> {
        let person = self.world.person().await?;
        let card: CardId = UuidV7Ids.generate();
        let standing = CardStanding::open(Currency::BRL);
        self.world.accounts.card(key(person.owner, card), standing);
        Ok(Carded { person, card })
    }

    pub(super) fn restate(&self, holder: Carded, standing: CardStanding) {
        let card = key(holder.person.owner, holder.card);
        self.world.accounts.card(card, standing);
    }

    /// A purchase of 1000 on `date`.
    pub(super) async fn purchase(
        &self,
        holder: Carded,
        date: &str,
    ) -> Outcome<EntryProfile<ExpenseKind>> {
        let details = charged(holder, 1_000, date)?;
        Ok(self.world.register(holder.person, details).await?)
    }

    pub(super) async fn refuses_to_move(
        &self,
        entry: &EntryProfile<ExpenseKind>,
        attempt: EntryDetails<ExpenseKind>,
    ) -> Outcome<()> {
        let result = self.world.entries.amend(edit(entry), attempt).await;
        ensure!(closed(&result), "money moved on a closed statement")
    }

    /// Gives a purchase on a closed statement another tag, which moves no money.
    pub(super) async fn retags(
        &self,
        holder: Carded,
        entry: &EntryProfile<ExpenseKind>,
    ) -> Outcome<()> {
        let tag = self.world.tag(holder.person.owner).await?;
        let person = Person {
            tag,
            ..holder.person
        };
        let retagged = charged(Carded { person, ..holder }, 1_000, "2026-02-09")?;
        self.world.entries.amend(edit(entry), retagged).await?;
        Ok(())
    }

    pub(super) async fn spent_on(&self, holder: Carded) -> Outcome<i64> {
        let query = CardQuery::new(holder.person.owner, holder.card, Currency::BRL);
        Ok(self.charges.charged(query).await?.minor_units())
    }
}

/// Runs each behaviour of a desk on both repositories.
macro_rules! desk_contract {
    ($($behaviour:ident)+) => {
        mod in_memory {
            use super::*;
            $(#[test]
            fn $behaviour() {
                let world = memory();
                let charges = world.flows.clone();
                run(super::$behaviour(Desk::new(world, charges))).unwrap().unwrap();
            })+
        }
        mod on_sqlite {
            use super::*;
            $(#[test]
            fn $behaviour() {
                let store = store().unwrap();
                let charges = SqliteCardCharges::new(store.clone());
                let desk = Desk::new(sqlite_over(&store), charges);
                run(super::$behaviour(desk)).unwrap().unwrap();
            })+
        }
    };
}

pub(super) use desk_contract;
