//! The records a recurrence may refer to.

use muninn_recurrences::application::{
    Availability, RecurrenceRefusal, ReferenceRefusal, Standing,
};
use muninn_recurrences::domain::{EditRequest, Reference, Terms};

use super::support::{
    Outcome, World, change, date, declaration, key, memory, plan, request, run, terms, user,
};

type Memory = World<muninn_recurrences::adapters::memory::InMemoryRecurrences>;

async fn refusal(world: &Memory, terms: Terms) -> Option<ReferenceRefusal> {
    let asked = request(key(user()));
    match world.book.declare(asked, declaration(terms)).await {
        Err(RecurrenceRefusal::Reference(refused)) => Some(refused),
        _ => None,
    }
}

#[test]
fn an_unknown_archived_or_foreign_currency_record_is_refused() {
    run(async {
        let world = memory();
        let terms = terms();
        let account: Reference = terms.payment().through();
        world.records.set(account, None);
        let found = refusal(&world, terms.clone()).await;
        assert_eq!(found, Some(ReferenceRefusal::Unknown(account)));
        let archived = Standing::new(Availability::Archived);
        world.records.set(account, Some(archived));
        let found = refusal(&world, terms.clone()).await;
        assert_eq!(found, Some(ReferenceRefusal::Archived(account)));
        let euros = Standing::new(Availability::Active).in_currency("EUR".parse()?);
        world.records.set(account, Some(euros));
        let found = refusal(&world, terms).await;
        assert_eq!(found, Some(ReferenceRefusal::CurrencyMismatch));
        Outcome::Ok(())
    })
    .unwrap();
}

#[test]
fn an_edit_keeps_a_record_archived_since() {
    run(async {
        let world = memory();
        let terms = terms();
        let account = terms.payment().through();
        let asked = request(key(user()));
        let declared = world
            .book
            .declare(asked, declaration(terms.clone()))
            .await?;
        let archived = Standing::new(Availability::Archived);
        world.records.set(account, Some(archived));
        let edit = EditRequest::new(plan(terms), date("2027-03-01"));
        assert!(world.book.edit(change(&declared), edit).await.is_ok());
        Ok(())
    })
    .unwrap();
}
