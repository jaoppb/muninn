//! The isolation contract of `muninn-core` on the statements of a card.

use muninn_cards::adapters::memory::MemoryCards;
use muninn_cards::adapters::sqlite::SqliteCards;
use muninn_cards::application::{
    AccountPayments, CardRefusal, Cards, Edit, PageQuery, StatementQuery, StatementTarget,
};
use muninn_cards::domain::{CardKey, CreditCardId};
use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::{Cause, StreamVersion};
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::testing::isolation::{Subject, check};
use muninn_shared::ids::UuidV7Ids;

use super::paying::{Accounts, Paying, date, paying};
use super::support::{register, request, run, store, user};

struct Statements<R>(Paying<R>);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Named {
    card_id: CreditCardId,
    closing: CalendarDate,
}

type Answer = Result<(String, u64), String>;

fn refused(refusal: &CardRefusal) -> String {
    refusal.to_string()
}

impl<R: Cards + AccountPayments + Clone> Statements<R> {
    /// The statement under test, when the list of the card holds it.
    async fn listed(&self, key: CardKey) -> Result<Option<Named>, Cause> {
        let page = self.0.book.list(key, StatementQuery::default()).await?;
        let closing = date("2026-03-03")?;
        let mut items = page.items().iter();
        let held = items.any(|item| item.dates().closing() == closing);
        let card_id = key.card_id();
        Ok(held.then_some(Named { card_id, closing }))
    }

    async fn answer(&self, actor: UserId, record: Named) -> Answer {
        let key = CardKey::new(actor, record.card_id);
        let found = self
            .0
            .book
            .get(key, record.closing)
            .await
            .map_err(|refusal| refused(&refusal))?;
        let view = found.view();
        let due = view.summary().dates().due().to_string();
        Ok((due, view.version().get().get()))
    }
}

impl<R: Cards + AccountPayments + Clone> Subject for Statements<R> {
    type Key = Named;
    type Answer = Answer;

    async fn create(&self, owner: UserId) -> Result<Named, Cause> {
        let card = register(&self.0.cards, owner, "Roxinho").await?;
        Ok(Named {
            card_id: card.key().card_id(),
            closing: date("2026-03-03")?,
        })
    }

    fn missing(&self) -> Named {
        Named {
            card_id: UuidV7Ids.generate(),
            closing: CalendarDate::new(2026, 3, 3).unwrap(),
        }
    }

    async fn read(&self, actor: UserId, record: Named) -> Result<Answer, Cause> {
        Ok(self.answer(actor, record).await)
    }

    async fn change(&self, actor: UserId, record: Named) -> Result<Answer, Cause> {
        let key = CardKey::new(actor, record.card_id);
        let seen = self.0.book.get(key, record.closing).await;
        let seen = seen.map_or(StreamVersion::FIRST, |found| found.view().version());
        let edit = Edit::new(request(actor, record.card_id), seen);
        let target = StatementTarget::new(edit, record.closing);
        let changed = self.0.book.change_due(target, date("2026-03-30")?).await;
        match changed {
            Ok(_) => Ok(self.answer(actor, record).await),
            Err(refusal) => Ok(Err(refused(&refusal))),
        }
    }

    async fn list(&self, actor: UserId) -> Result<Vec<Named>, Cause> {
        every_listed(self, actor).await
    }
}

async fn every_listed<R: Cards + AccountPayments + Clone>(
    statements: &Statements<R>,
    actor: UserId,
) -> Result<Vec<Named>, Cause> {
    let cards = statements.0.cards.list(actor, PageQuery::default()).await?;
    let mut found = Vec::new();
    for card in cards.items() {
        found.extend(statements.listed(card.key()).await?);
    }
    Ok(found)
}

fn isolated<R: Cards + AccountPayments + Clone>(repository: R) {
    let outcome = run(async {
        let paying = paying(repository, Accounts::default()).await?;
        // A purchase makes March 3rd a listed statement of every card.
        paying.buy("2026-03-01", 100)?;
        check(&Statements(paying), user(), user()).await?;
        Ok::<_, Box<dyn std::error::Error + Send + Sync>>(())
    });
    outcome.unwrap().unwrap();
}

#[test]
fn statements_in_memory_keep_to_themselves() {
    isolated(MemoryCards::default());
}

#[test]
fn statements_on_sqlite_keep_to_themselves() {
    isolated(SqliteCards::new(store().unwrap()));
}
