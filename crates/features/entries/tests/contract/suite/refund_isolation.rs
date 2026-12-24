//! The isolation contract of `muninn-core` on refunds.

use super::entry_cards_desk::Carded;
use super::refund_support::{Refunding, refund_contract, request, values};
use super::support::{Outcome, user};
use muninn_core::event_store::{Cause, StreamVersion};
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::money::Currency;
use muninn_core::testing::isolation::{Subject, check};
use muninn_entries::application::{
    Amendment, CardCharges, CardQuery, EntryRepository, ItemRepository, RefundKey, RefundProfile,
    RefundRepository,
};
use muninn_entries::domain::{ExpenseKind, PlaceKind, RefundId, TagKind};
use muninn_shared::ids::UuidV7Ids;
use std::sync::{Mutex, PoisonError};

struct Isolated<R, P, T, F, C> {
    env: Refunding<R, P, T, F, C>,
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
        let person = self.env.desk.world.person_of(owner).await?;
        let card = UuidV7Ids.generate();
        let standing = muninn_entries::application::CardStanding::open(Currency::BRL);
        let query = CardQuery::new(owner, card, Currency::BRL);
        self.env.desk.world.accounts.card(query, standing);
        let holder = Carded { person, card };
        let purchase = self.env.bought(holder, "2026-03-01").await?;
        let found = self.env.refund(&purchase, values(100, "2026-03-05")?);
        let refund = found.await?.refund().registration().refund_id();
        self.made
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(refund);
        Ok(refund)
    }

    fn missing(&self) -> RefundId {
        UuidV7Ids.generate()
    }

    async fn read(&self, actor: UserId, record: RefundId) -> Result<Self::Answer, Cause> {
        let found = self.env.refunds.get(RefundKey::new(actor, record)).await;
        Ok(found.map_err(|refusal| refusal.to_string()))
    }

    async fn change(&self, actor: UserId, record: RefundId) -> Result<Self::Answer, Cause> {
        let edit = Amendment::new(request(actor, record), StreamVersion::FIRST);
        let voided = self.env.refunds.void(edit).await;
        Ok(voided.map_err(|refusal| refusal.to_string()))
    }

    async fn list(&self, actor: UserId) -> Result<Vec<RefundId>, Cause> {
        let made = self
            .made
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        Ok(readable(&self.env, actor, made).await)
    }
}

/// Those of `made` that `actor` can read.
async fn readable<R, P, T, F, C>(
    env: &Refunding<R, P, T, F, C>,
    actor: UserId,
    made: Vec<RefundId>,
) -> Vec<RefundId>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: muninn_entries::application::AccountFlows,
    C: CardCharges,
{
    let mut readable = Vec::new();
    for refund in made {
        let found = env.refunds.get(RefundKey::new(actor, refund)).await;
        readable.extend(found.is_ok().then_some(refund));
    }
    readable
}

async fn a_person_cannot_read_or_change_anothers_refund<R, P, T, F, C>(
    env: Refunding<R, P, T, F, C>,
) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind> + RefundRepository,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    F: muninn_entries::application::AccountFlows,
    C: CardCharges,
{
    let subject = Isolated {
        env,
        made: Mutex::default(),
    };
    Ok(check(&subject, user(), user()).await?)
}

refund_contract!(a_person_cannot_read_or_change_anothers_refund);
