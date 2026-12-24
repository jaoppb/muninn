//! What both repositories and the refund use cases must do.

use std::sync::{Arc, Mutex, PoisonError};

use muninn_core::calendar::Instant;
use muninn_core::event_store::{Cause, StreamVersion};
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::money::{Currency, InstallmentRefund, Money};
use muninn_core::testing::isolation::{Subject, check};
use muninn_entries::adapters::memory_entries::MemoryExpenses;
use muninn_entries::adapters::sqlite::{SqliteCardCharges, SqliteExpenses};
use muninn_entries::application::{
    Amendment, CardCharges, CardQuery, EntryRefusal, EntryRepository, ItemRepository,
    RefundBook, RefundKey, RefundProfile, RefundRefusal, RefundRepository, RefundRequest,
    RefundValues, WriteError,
};
use muninn_entries::domain::{
    Amount, EntryDetails, EntryId, EntryProfile, ExpenseKind, PlaceKind, RefundId, TagKind,
};
use muninn_shared::clock::ManualClock;
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::read_models::Selection;

use super::entry_accounts::Accounts;
use super::entry_behaviours::edit;
use super::entry_cards_desk::{Carded, Desk, charged, on_account};
use super::entry_support::{memory, sqlite_over, store};
use super::support::{Outcome, ensure, run, user};

/// A desk, and the refunds over the same expenses.
struct Refunding<R, P, T, F, C> {
    desk: Desk<R, P, T, F, C>,
    refunds: RefundBook<R, Accounts>,
    clock: ManualClock,
}

impl<R, P, T, F, C> Refunding<R, P, T, F, C>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: muninn_entries::application::AccountFlows,
    C: CardCharges,
{
    fn new(desk: Desk<R, P, T, F, C>, expenses: R) -> Self {
        let clock = ManualClock::new(Instant::from_unix_millis(1_000));
        let cards = desk.world.accounts.clone();
        let refunds = RefundBook::new(expenses, cards, Arc::new(clock.clone()));
        Self {
            desk,
            refunds,
            clock,
        }
    }

    async fn bought(&self, holder: Carded, date: &str) -> Outcome<EntryProfile<ExpenseKind>> {
        self.desk.purchase(holder, date).await
    }

    async fn refund(
        &self,
        of: &EntryProfile<ExpenseKind>,
        values: RefundValues,
    ) -> Result<RefundProfile, RefundRefusal> {
        let id: RefundId = UuidV7Ids.generate();
        let request = request(of.key().owner(), id);
        self.refunds
            .register(request, of.key().entry_id(), values)
            .await
    }
}

fn request(owner: UserId, refund: RefundId) -> RefundRequest {
    RefundRequest::new(RefundKey::new(owner, refund), UuidV7Ids.generate())
}

fn values(minor_units: i64, date: &str) -> Outcome<RefundValues> {
    let amount = Amount::new(Money::new(minor_units, Currency::BRL))?;
    Ok(RefundValues::new(amount, date.parse()?))
}

fn seen(found: &RefundProfile) -> Amendment {
    let refund = found.refund().registration().refund_id();
    let owner = found.purchase().owner();
    Amendment::new(request(owner, refund), found.version())
}

fn key(found: &RefundProfile) -> RefundKey {
    let refund = found.refund().registration().refund_id();
    RefundKey::new(found.purchase().owner(), refund)
}

fn amount(found: &RefundProfile) -> i64 {
    let details = found.refund().registration().details();
    details.amount().money().minor_units()
}

fn rule(found: &RefundProfile) -> InstallmentRefund {
    found.refund().registration().details().terms().rule()
}

fn posted(found: &RefundProfile) -> String {
    found.refund().registration().details().posted().to_string()
}

async fn a_refund_is_kept_and_lowers_what_was_charged<R, P, T, F, C>(
    it: Refunding<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: muninn_entries::application::AccountFlows,
    C: CardCharges,
{
    let ana = it.desk.holder().await?;
    let purchase = it.bought(ana, "2026-03-01").await?;
    let found = it.refund(&purchase, values(300, "2026-03-05")?).await?;
    ensure!(it.refunds.get(key(&found)).await? == found, "not stored")?;
    ensure!(found.version() == StreamVersion::FIRST, "version")?;
    ensure!(posted(&found) == "2026-03-05", "posted")?;
    ensure!(it.desk.spent_on(ana).await? == 700, "the sum")
}

async fn a_refund_takes_the_rule_of_the_card_unless_it_says<R, P, T, F, C>(
    it: Refunding<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: muninn_entries::application::AccountFlows,
    C: CardCharges,
{
    let ana = it.desk.holder().await?;
    let card = CardQuery::new(ana.person.owner, ana.card, Currency::BRL);
    it.desk
        .world
        .accounts
        .ruled(card, InstallmentRefund::Spread);
    let purchase = it.bought(ana, "2026-03-01").await?;
    let plain = it.refund(&purchase, values(100, "2026-03-05")?).await?;
    ensure!(rule(&plain) == InstallmentRefund::Spread, "not the card's")?;
    let said = values(100, "2026-03-05")?.ruled(Some(InstallmentRefund::CancelNext));
    let own = it.refund(&purchase, said).await?;
    ensure!(rule(&own) == InstallmentRefund::CancelNext, "not its own")?;
    let plain = it.refunds.get(key(&plain)).await?;
    let restated = it.refunds.amend(seen(&plain), values(150, "2026-03-05")?);
    ensure!(rule(&restated.await?) == InstallmentRefund::Spread, "lost")
}

async fn a_refund_is_amended_and_voided<R, P, T, F, C>(
    it: Refunding<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: muninn_entries::application::AccountFlows,
    C: CardCharges,
{
    let ana = it.desk.holder().await?;
    let purchase = it.bought(ana, "2026-03-01").await?;
    let first = it.refund(&purchase, values(300, "2026-03-05")?).await?;
    let same = it.refunds.amend(seen(&first), values(300, "2026-03-05")?);
    ensure!(same.await? == first, "identical values changed it")?;
    let changed = it.refunds.amend(seen(&first), values(400, "2026-03-06")?);
    let changed = changed.await?;
    ensure!(amount(&changed) == 400, "not changed")?;
    ensure!(it.desk.spent_on(ana).await? == 600, "amended")?;
    let voided = it.refunds.void(seen(&changed)).await?;
    ensure!(it.desk.spent_on(ana).await? == 1_000, "voided")?;
    let again = it.refunds.void(seen(&voided)).await;
    ensure!(matches!(again, Err(RefundRefusal::State(_))), "voided twice")
}

async fn refunds_come_to_at_most_what_was_bought<R, P, T, F, C>(
    it: Refunding<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: muninn_entries::application::AccountFlows,
    C: CardCharges,
{
    let ana = it.desk.holder().await?;
    let purchase = it.bought(ana, "2026-03-01").await?;
    let first = it.refund(&purchase, values(600, "2026-03-05")?).await?;
    let over = it.refund(&purchase, values(401, "2026-03-05")?).await;
    ensure!(matches!(over, Err(RefundRefusal::ExceedsPurchase)), "over")?;
    let rest = it.refund(&purchase, values(400, "2026-03-05")?).await?;
    let grown = it.refunds.amend(seen(&rest), values(401, "2026-03-05")?);
    ensure!(
        matches!(grown.await, Err(RefundRefusal::ExceedsPurchase)),
        "amended over"
    )?;
    let first = it.refunds.get(key(&first)).await?;
    it.refunds.void(seen(&first)).await?;
    it.refund(&purchase, values(600, "2026-03-05")?).await?;
    ensure!(it.desk.spent_on(ana).await? == 0, "all of it")
}

async fn only_a_live_card_purchase_is_refunded<R, P, T, F, C>(
    it: Refunding<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: muninn_entries::application::AccountFlows,
    C: CardCharges,
{
    let ana = it.desk.holder().await?;
    let purchase = it.bought(ana, "2026-03-01").await?;
    let early = it.refund(&purchase, values(1, "2026-02-28")?).await;
    ensure!(matches!(early, Err(RefundRefusal::BeforePurchase)), "early")?;
    let dollars = Amount::new(Money::new(1, "USD".parse()?))?;
    let foreign = RefundValues::new(dollars, "2026-03-05".parse()?);
    let foreign = it.refund(&purchase, foreign).await;
    ensure!(matches!(foreign, Err(RefundRefusal::Currency)), "currency")?;
    let cash = on_account(ana, 100, "2026-03-01")?;
    let cash = it.desk.world.register(ana.person, cash).await?;
    let cash = it.refund(&cash, values(1, "2026-03-05")?).await;
    ensure!(matches!(cash, Err(RefundRefusal::NotACardPurchase)), "account")?;
    let gone = it.desk.world.entries.void(edit(&purchase)).await?;
    let gone = it.refund(&gone, values(1, "2026-03-05")?).await;
    ensure!(matches!(gone, Err(RefundRefusal::ExpenseVoided)), "voided")?;
    let nothing: EntryId = UuidV7Ids.generate();
    let asked = request(ana.person.owner, UuidV7Ids.generate());
    let missing = it.refunds.register(asked, nothing, values(1, "2026-03-05")?);
    ensure!(
        matches!(missing.await, Err(RefundRefusal::UnknownExpense)),
        "missing"
    )
}

async fn a_used_id_and_a_stale_version_are_refused<R, P, T, F, C>(
    it: Refunding<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: muninn_entries::application::AccountFlows,
    C: CardCharges,
{
    let ana = it.desk.holder().await?;
    let purchase = it.bought(ana, "2026-03-01").await?;
    let first = it.refund(&purchase, values(100, "2026-03-05")?).await?;
    let again = it.refunds.register(
        request(ana.person.owner, first.refund().registration().refund_id()),
        purchase.key().entry_id(),
        values(100, "2026-03-05")?,
    );
    ensure!(
        matches!(again.await, Err(RefundRefusal::Write(WriteError::IdTaken))),
        "the id was used twice"
    )?;
    it.refund(&purchase, values(100, "2026-03-05")?).await?;
    let stale = it.refunds.void(seen(&first)).await;
    ensure!(
        matches!(stale, Err(RefundRefusal::Write(WriteError::Stale))),
        "a stale change went through"
    )
}

async fn a_refunded_purchase_keeps_what_the_refund_needs<R, P, T, F, C>(
    it: Refunding<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: muninn_entries::application::AccountFlows,
    C: CardCharges,
{
    let ana = it.desk.holder().await?;
    let purchase = it.bought(ana, "2026-03-01").await?;
    let refund = it.refund(&purchase, values(400, "2026-03-05")?).await?;
    let entries = &it.desk.world.entries;
    let voided = entries.void(edit(&purchase)).await;
    ensure!(refused(&voided), "voided")?;
    let attempts: [EntryDetails<ExpenseKind>; 3] = [
        charged(ana, 399, "2026-03-01")?,
        charged(ana, 1_000, "2026-03-06")?,
        on_account(ana, 1_000, "2026-03-01")?,
    ];
    for attempt in attempts {
        let amended = entries.amend(edit(&purchase), attempt).await;
        ensure!(refused(&amended), "amended")?;
    }
    let allowed = charged(ana, 400, "2026-03-05")?;
    let amended = entries.amend(edit(&purchase), allowed).await?;
    it.refunds.void(seen(&refund)).await?;
    entries.void(edit(&amended)).await?;
    Ok(())
}

fn refused(result: &Result<EntryProfile<ExpenseKind>, EntryRefusal>) -> bool {
    matches!(result, Err(EntryRefusal::Refunded))
}

async fn a_closed_statement_takes_no_change<R, P, T, F, C>(
    it: Refunding<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: muninn_entries::application::AccountFlows,
    C: CardCharges,
{
    let ana = it.desk.holder().await?;
    let purchase = it.bought(ana, "2026-02-01").await?;
    let old = it.refund(&purchase, values(100, "2026-02-05")?).await?;
    let amended = it.refunds.amend(seen(&old), values(200, "2026-02-05")?);
    ensure!(
        matches!(amended.await, Err(RefundRefusal::StatementClosed)),
        "amended"
    )?;
    let voided = it.refunds.void(seen(&old)).await;
    ensure!(
        matches!(voided, Err(RefundRefusal::StatementClosed)),
        "voided"
    )
}

async fn a_late_refund_goes_on_the_statement_open_today<R, P, T, F, C>(
    it: Refunding<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: muninn_entries::application::AccountFlows,
    C: CardCharges,
{
    let ana = it.desk.holder().await?;
    let purchase = it.bought(ana, "2026-02-01").await?;
    let march = "2026-03-01".parse::<muninn_core::calendar::CalendarDate>()?;
    it.clock.set(Instant::from_unix_millis(1_772_366_400_000));
    let late = it.refund(&purchase, values(100, "2026-02-05")?).await?;
    ensure!(posted(&late) == march.to_string(), "not posted today")?;
    let changed = it.refunds.amend(seen(&late), values(200, "2026-02-05")?);
    ensure!(posted(&changed.await?) == march.to_string(), "moved")
}

struct Isolated<R, P, T, F, C> {
    it: Refunding<R, P, T, F, C>,
    made: Mutex<Vec<RefundId>>,
}

impl<R, P, T, F, C> Subject for Isolated<R, P, T, F, C>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: muninn_entries::application::AccountFlows,
    C: CardCharges,
{
    type Key = RefundId;
    type Answer = Result<RefundProfile, String>;

    async fn create(&self, owner: UserId) -> Result<RefundId, Cause> {
        let person = self.it.desk.world.person_of(owner).await?;
        let card = UuidV7Ids.generate();
        let standing = muninn_entries::application::CardStanding::open(Currency::BRL);
        let query = CardQuery::new(owner, card, Currency::BRL);
        self.it.desk.world.accounts.card(query, standing);
        let holder = Carded { person, card };
        let purchase = self.it.bought(holder, "2026-03-01").await?;
        let found = self.it.refund(&purchase, values(100, "2026-03-05")?);
        let refund = found.await?.refund().registration().refund_id();
        let mut made = self.made.lock().unwrap_or_else(PoisonError::into_inner);
        made.push(refund);
        Ok(refund)
    }

    fn missing(&self) -> RefundId {
        UuidV7Ids.generate()
    }

    async fn read(&self, actor: UserId, record: RefundId) -> Result<Self::Answer, Cause> {
        let found = self.it.refunds.get(RefundKey::new(actor, record)).await;
        Ok(found.map_err(|refusal| refusal.to_string()))
    }

    async fn change(&self, actor: UserId, record: RefundId) -> Result<Self::Answer, Cause> {
        let edit = Amendment::new(request(actor, record), StreamVersion::FIRST);
        let voided = self.it.refunds.void(edit).await;
        Ok(voided.map_err(|refusal| refusal.to_string()))
    }

    async fn list(&self, actor: UserId) -> Result<Vec<RefundId>, Cause> {
        let made = self
            .made
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let mut readable = Vec::new();
        for refund in made {
            let found = self.it.refunds.get(RefundKey::new(actor, refund)).await;
            readable.extend(found.is_ok().then_some(refund));
        }
        Ok(readable)
    }
}

async fn a_person_cannot_read_or_change_anothers_refund<R, P, T, F, C>(
    it: Refunding<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: muninn_entries::application::AccountFlows,
    C: CardCharges,
{
    let subject = Isolated {
        it,
        made: Mutex::default(),
    };
    Ok(check(&subject, user(), user()).await?)
}

macro_rules! contract {
    ($($behaviour:ident)+) => {
        mod in_memory {
            use super::*;
            $(#[test]
            fn $behaviour() {
                let world = memory();
                let expenses: MemoryExpenses = world.flows.clone();
                let desk = Desk::new(world, expenses.clone());
                run(super::$behaviour(Refunding::new(desk, expenses)))
                    .unwrap()
                    .unwrap();
            })+
        }
        mod on_sqlite {
            use super::*;
            $(#[test]
            fn $behaviour() {
                let store = store().unwrap();
                let charges = SqliteCardCharges::new(store.clone());
                let desk = Desk::new(sqlite_over(&store), charges);
                let expenses = SqliteExpenses::new(store);
                run(super::$behaviour(Refunding::new(desk, expenses)))
                    .unwrap()
                    .unwrap();
            })+
        }
    };
}

contract!(
    a_refund_is_kept_and_lowers_what_was_charged
    a_refund_takes_the_rule_of_the_card_unless_it_says
    a_refund_is_amended_and_voided
    refunds_come_to_at_most_what_was_bought
    only_a_live_card_purchase_is_refunded
    a_used_id_and_a_stale_version_are_refused
    a_refunded_purchase_keeps_what_the_refund_needs
    a_closed_statement_takes_no_change
    a_late_refund_goes_on_the_statement_open_today
    a_person_cannot_read_or_change_anothers_refund
);

async fn kept_across_a_rebuild(store: muninn_shared::store::Store) -> Outcome<()> {
    let desk = Desk::new(sqlite_over(&store), SqliteCardCharges::new(store.clone()));
    let it = Refunding::new(desk, SqliteExpenses::new(store.clone()));
    let ana = it.desk.holder().await?;
    let purchase = it.bought(ana, "2026-03-01").await?;
    let first = it.refund(&purchase, values(100, "2026-03-05")?).await?;
    let gone = it.refund(&purchase, values(200, "2026-03-05")?).await?;
    it.refunds.void(seen(&gone)).await?;
    let before = it.refunds.get(key(&first)).await?;
    store.rebuild(&Selection::All).await?;
    ensure!(it.refunds.get(key(&first)).await? == before, "the rebuild")?;
    ensure!(it.desk.spent_on(ana).await? == 900, "the sum")
}

#[test]
fn a_rebuild_keeps_the_refunds() {
    let store = store().unwrap();
    run(kept_across_a_rebuild(store)).unwrap().unwrap();
}
