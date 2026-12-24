//! The isolation contract of `muninn-core` on credit cards.

use std::sync::atomic::{AtomicU32, Ordering};

use muninn_cards::application::{CardRefusal, Cards, Edit, PageQuery};
use muninn_cards::domain::{CardKey, CardName, CardProfile, CreditCardId};
use muninn_core::event_store::{Cause, StreamVersion};
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::testing::isolation::{Subject, check};
use muninn_shared::ids::UuidV7Ids;

use super::support::{Book, details, memory, register, request, run, sqlite, user};

static RENAMES: AtomicU32 = AtomicU32::new(0);

/// A name no change has used. A `u32` has 10 digits at most, so it never reads as a card number,
/// which a random UUID sometimes does.
fn renamed(number: u32) -> String {
    format!("Card {number}")
}

struct Carded<R>(Book<R>);

impl<R: Cards> Subject for Carded<R> {
    type Key = CreditCardId;
    type Answer = Result<CardProfile, String>;

    async fn create(&self, owner: UserId) -> Result<CreditCardId, Cause> {
        let found = register(&self.0, owner, "Roxinho").await?;
        Ok(found.key().card_id())
    }

    fn missing(&self) -> CreditCardId {
        UuidV7Ids.generate()
    }

    async fn read(&self, actor: UserId, record: CreditCardId) -> Result<Self::Answer, Cause> {
        Ok(answer(self.0.get(CardKey::new(actor, record)).await))
    }

    async fn change(&self, actor: UserId, record: CreditCardId) -> Result<Self::Answer, Cause> {
        let found = self.0.get(CardKey::new(actor, record)).await;
        let seen = found.map_or(StreamVersion::FIRST, |found| found.version());
        let edit = Edit::new(request(actor, record), seen);
        let wanted = details(&renamed(RENAMES.fetch_add(1, Ordering::Relaxed)))?;
        Ok(answer(self.0.edit(edit, wanted).await))
    }

    async fn list(&self, actor: UserId) -> Result<Vec<CreditCardId>, Cause> {
        let page = self.0.list(actor, PageQuery::default()).await?;
        Ok(page
            .items()
            .iter()
            .map(|found| found.key().card_id())
            .collect())
    }
}

fn answer(result: Result<CardProfile, CardRefusal>) -> Result<CardProfile, String> {
    result.map_err(|refusal| refusal.to_string())
}

#[test]
fn cards_in_memory_keep_to_themselves() {
    let outcome = run(check(&Carded(memory()), user(), user()));
    outcome.unwrap().unwrap();
}

#[test]
fn cards_on_sqlite_keep_to_themselves() {
    let outcome = run(check(&Carded(sqlite().unwrap()), user(), user()));
    outcome.unwrap().unwrap();
}

#[test]
fn the_names_of_a_change_are_never_refused() {
    let mut numbers = (0..100_000).chain(u32::MAX - 100_000..=u32::MAX);
    assert!(numbers.all(|number| CardName::parse(&renamed(number)).is_ok()));
}
