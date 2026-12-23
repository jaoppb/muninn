//! What a closed statement and a card refuse, on both repositories.

use muninn_core::ids::IdGenerator as _;
use muninn_core::money::Currency;
use muninn_entries::adapters::sqlite::SqliteCardCharges;
use muninn_entries::application::{
    AccountFlows, CardCharges, CardStanding, EntryRefusal, EntryRepository, ItemRepository,
    Reference, ReferenceRefusal,
};
use muninn_entries::domain::{EntryProfile, ExpenseKind, PlaceKind, TagKind};
use muninn_shared::ids::UuidV7Ids;

use super::entry_behaviours::edit;
use super::entry_cards_desk::{Carded, Desk, charged, closed, desk_contract, on_account};
use super::entry_support::{Person, memory, sqlite_over, store};
use super::support::{Outcome, ensure, run, user};

async fn a_closed_statement_takes_late_entries_but_keeps_its_money<R, P, T, F, C>(
    desk: Desk<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
    C: CardCharges,
{
    let ana = desk.holder().await?;
    let late = desk.purchase(ana, "2026-02-09").await?;
    let attempts = [
        charged(ana, 999, "2026-02-09")?,
        charged(ana, 1_000, "2026-02-08")?,
        charged(ana, 1_000, "2026-03-01")?,
        on_account(ana, 1_000, "2026-02-09")?,
    ];
    for attempt in attempts {
        desk.refuses_to_move(&late, attempt).await?;
    }
    let voided = desk.world.entries.void(edit(&late)).await;
    ensure!(closed(&voided), "voided on a closed statement")?;
    desk.retags(ana, &late).await?;
    ensure!(desk.spent_on(ana).await? == 1_000, "changed")
}

async fn a_purchase_cannot_be_moved_into_a_closed_statement<R, P, T, F, C>(
    desk: Desk<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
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

async fn only_the_persons_own_card_pays<R, P, T, F, C>(desk: Desk<R, P, T, F, C>) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
    C: CardCharges,
{
    let ana = desk.holder().await?;
    let stranger = desk.holder().await?.card;
    for card in [stranger, UuidV7Ids.generate()] {
        let details = charged(Carded { card, ..ana }, 10, "2026-03-01")?;
        let result = desk.world.register(ana.person, details).await;
        refused(&result, ReferenceRefusal::Unknown(Reference::Card))?;
    }
    Ok(())
}

async fn an_archived_card_keeps_what_it_has_but_takes_nothing_new<R, P, T, F, C>(
    desk: Desk<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
    C: CardCharges,
{
    let ana = desk.holder().await?;
    let kept = desk.purchase(ana, "2026-03-01").await?;
    desk.restate(ana, CardStanding::open(Currency::BRL).archived());
    let again = charged(ana, 10, "2026-03-02")?;
    desk.world.entries.amend(edit(&kept), again.clone()).await?;
    let result = desk.world.register(ana.person, again).await;
    refused(&result, ReferenceRefusal::Archived(Reference::Card))
}

async fn a_card_pays_in_its_currency_only<R, P, T, F, C>(desk: Desk<R, P, T, F, C>) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
    C: CardCharges,
{
    let ana = desk.holder().await?;
    desk.restate(ana, CardStanding::open("USD".parse()?));
    let details = charged(ana, 10, "2026-03-01")?;
    let result = desk.world.register(ana.person, details).await;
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
    P: ItemRepository<Kind = PlaceKind>,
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

desk_contract!(
    a_closed_statement_takes_late_entries_but_keeps_its_money
    a_purchase_cannot_be_moved_into_a_closed_statement
    only_the_persons_own_card_pays
    an_archived_card_keeps_what_it_has_but_takes_nothing_new
    a_card_pays_in_its_currency_only
    each_person_is_charged_their_own
);
