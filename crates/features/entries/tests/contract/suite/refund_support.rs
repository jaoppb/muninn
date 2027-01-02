//! The desk the refund behaviours run on, on both repositories.

use super::entry_accounts::Accounts;
use super::entry_cards_desk::{Carded, Desk};
use super::support::Outcome;
use muninn_core::calendar::{CalendarDate, Clock as _, Instant};
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::money::{Currency, InstallmentRefund, Money};
use muninn_entries::application::{
    Amendment, CardCharges, EntryRepository, ItemRepository, PortError, RefundBook, RefundCalendar,
    RefundDraft, RefundKey, RefundProfile, RefundRefusal, RefundRepository, RefundRequest,
    RefundValues, Today, WriteError,
};
use muninn_entries::domain::{Amount, EntryProfile, ExpenseKind, PlaceKind, RefundId, TagKind};
use muninn_shared::clock::ManualClock;
use muninn_shared::ids::UuidV7Ids;
use std::sync::Arc;

/// Everyone's today, as the day in UTC of the desk's clock.
pub(super) struct Days(ManualClock);

impl Today for Days {
    fn today(
        &self,
        _owner: UserId,
    ) -> impl Future<Output = Result<CalendarDate, PortError>> + Send {
        std::future::ready(Ok(self.0.now().utc_date()))
    }
}

fn calendar(clock: &ManualClock) -> RefundCalendar<Days> {
    RefundCalendar::new(Arc::new(clock.clone()), Days(clock.clone()))
}

/// A desk, and the refunds over the same expenses.
pub(super) struct Refunding<R, P, T, F, C> {
    pub(super) desk: Desk<R, P, T, F, C>,
    pub(super) refunds: RefundBook<R, Accounts, Days>,
    pub(super) clock: ManualClock,
}

impl<R, P, T, F, C> Refunding<R, P, T, F, C>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: muninn_entries::application::AccountFlows,
    C: CardCharges,
{
    pub(super) fn new(desk: Desk<R, P, T, F, C>, expenses: R) -> Self {
        let clock = ManualClock::new(Instant::from_unix_millis(1_000));
        let cards = desk.world.accounts.clone();
        let refunds = RefundBook::new(expenses, cards, calendar(&clock));
        Self {
            desk,
            refunds,
            clock,
        }
    }

    pub(super) async fn bought(
        &self,
        holder: Carded,
        date: &str,
    ) -> Outcome<EntryProfile<ExpenseKind>> {
        self.desk.purchase(holder, date).await
    }

    pub(super) async fn refund(
        &self,
        bought: &EntryProfile<ExpenseKind>,
        values: RefundValues,
    ) -> Result<RefundProfile, RefundRefusal> {
        let refund: RefundId = UuidV7Ids.generate();
        let request = request(bought.key().owner(), refund);
        let draft = RefundDraft::new(bought.key().entry_id(), values);
        self.refunds.register(request, draft).await
    }
}

pub(super) fn request(owner: UserId, refund: RefundId) -> RefundRequest {
    RefundRequest::new(RefundKey::new(owner, refund), UuidV7Ids.generate())
}

pub(super) fn values(minor_units: i64, date: &str) -> Outcome<RefundValues> {
    let amount = Amount::new(Money::new(minor_units, Currency::BRL))?;
    Ok(RefundValues::new(amount, date.parse()?))
}

pub(super) fn seen(found: &RefundProfile) -> Amendment {
    let refund = found.refund().registration().refund_id();
    let owner = found.purchase().owner();
    Amendment::new(request(owner, refund), found.version())
}

pub(super) fn key(found: &RefundProfile) -> RefundKey {
    let refund = found.refund().registration().refund_id();
    RefundKey::new(found.purchase().owner(), refund)
}

pub(super) fn amount(found: &RefundProfile) -> i64 {
    let details = found.refund().registration().details();
    details.amount().money().minor_units()
}

pub(super) fn rule(found: &RefundProfile) -> InstallmentRefund {
    found.refund().registration().details().terms().rule()
}

pub(super) fn posted(found: &RefundProfile) -> String {
    found.refund().registration().details().posted().to_string()
}

/// Why a use case refused, `went through` when it did not.
pub(super) fn why(result: &Result<RefundProfile, RefundRefusal>) -> &'static str {
    match result {
        Err(RefundRefusal::ExceedsPurchase) => "exceeds",
        Err(RefundRefusal::BeforePurchase) => "before",
        Err(RefundRefusal::Currency) => "currency",
        Err(RefundRefusal::NotACardPurchase) => "account",
        Err(RefundRefusal::ExpenseVoided) => "voided",
        Err(RefundRefusal::UnknownExpense) => "missing",
        Err(RefundRefusal::Write(WriteError::IdTaken)) => "taken",
        Err(RefundRefusal::Write(WriteError::Stale)) => "stale",
        Err(RefundRefusal::StatementClosed) => "closed",
        Err(_) => "another refusal",
        Ok(_) => "went through",
    }
}

macro_rules! refund_contract {
    ($($behaviour:ident)+) => {
        mod in_memory {
            $(#[test]
            fn $behaviour() {
                let world = crate::suite::entry_support::memory();
                let expenses: muninn_entries::adapters::memory_entries::MemoryExpenses = world.flows.clone();
                let desk = crate::suite::entry_cards_desk::Desk::new(world, expenses.clone());
                crate::suite::support::run(super::$behaviour(crate::suite::refund_support::Refunding::new(desk, expenses)))
                    .unwrap()
                    .unwrap();
            })+
        }
        mod on_sqlite {
            $(#[test]
            fn $behaviour() {
                let store = crate::suite::entry_support::store().unwrap();
                let charges = muninn_entries::adapters::sqlite::SqliteCardCharges::new(store.clone());
                let desk = crate::suite::entry_cards_desk::Desk::new(crate::suite::entry_support::sqlite_over(&store), charges);
                let expenses = muninn_entries::adapters::sqlite::SqliteExpenses::new(store);
                crate::suite::support::run(super::$behaviour(crate::suite::refund_support::Refunding::new(desk, expenses)))
                    .unwrap()
                    .unwrap();
            })+
        }
    };
}

pub(super) use refund_contract;
