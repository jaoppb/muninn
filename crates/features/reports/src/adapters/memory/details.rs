//! What a month lists beyond its totals, from what is held.

use muninn_cards::events::CreditCardId;
use muninn_core::Uuid;
use muninn_core::money::MoneyError;

use super::cards::HeldCard;
use super::{Held, HeldEntry};
use crate::adapters::changes::{Carded, Holder};
use crate::adapters::statements::{Purchased, Recorded, of_card};
use crate::application::{MonthQuery, PortError};
use crate::domain::{
    CardId, CardStatements, Charge, Details, Entries, Expense, Month, Moved, Movement, Route,
    Share, Tag, TransferId,
};

fn share(entry: &HeldEntry) -> Result<Share, MoneyError> {
    let posted = &entry.posted;
    let amount = posted.net().checked_neg()?;
    Ok(Share::new(posted.tags().to_vec(), amount))
}

/// The owner's expenses, on any date.
fn spent(held: &Held, query: MonthQuery) -> impl Iterator<Item = &HeldEntry> {
    let entries = held.entries.iter();
    let own = entries.filter(move |(key, entry)| {
        key.stream_type == "entries.expense" && entry.owner == query.owner()
    });
    own.map(|(_, entry)| entry)
}

fn of_the_month(held: &Held, query: MonthQuery) -> impl Iterator<Item = &HeldEntry> {
    let found = spent(held, query);
    found.filter(move |entry| Month::containing(entry.posted.date()) == query.month())
}

fn expense(entry: &HeldEntry) -> Option<Result<Expense, MoneyError>> {
    let Holder::Account(_, method) = entry.posted.holder() else {
        return None;
    };
    Some(share(entry).map(|share| Expense::new(method, share)))
}

fn expenses(held: &Held, query: MonthQuery) -> Result<Vec<Expense>, MoneyError> {
    of_the_month(held, query).filter_map(expense).collect()
}

fn charges(held: &Held, query: MonthQuery) -> Result<Vec<Charge>, MoneyError> {
    let found = of_the_month(held, query);
    let left = found.filter(|entry| entry.posted.net().minor_units() != 0);
    let carded = left.filter_map(|entry| {
        let card = entry.posted.card()?.card();
        Some(share(entry).map(|share| Charge::new(card, share)))
    });
    carded.collect()
}

fn transfers(held: &Held, query: MonthQuery) -> Vec<Moved> {
    let every = held.moves.transfers.iter();
    let own = every.filter(move |(_, transfer)| transfer.owner == query.owner());
    let dated = own.filter_map(move |(transfer_id, transfer)| {
        let [out, into] = &transfer.legs;
        let route = Route::new(out.account()?, into.account()?);
        let transfer = TransferId::from(Uuid::from(*transfer_id));
        let movement = Movement::new(into.date(), into.signed());
        let moved = Moved::new(transfer, movement, route);
        (Month::containing(into.date()) == query.month()).then_some(moved)
    });
    dated.collect()
}

fn purchased(entry: &HeldEntry) -> Option<Purchased> {
    let posted = &entry.posted;
    let tags = posted.tags().to_vec();
    let billable = posted.billable()?;
    Some(Purchased::new(tags, billable))
}

fn purchases(held: &Held, query: MonthQuery, card: CardId) -> Vec<Purchased> {
    let own =
        spent(held, query).filter(|entry| entry.posted.card().map(Carded::card) == Some(card));
    own.filter_map(purchased).collect()
}

/// One held card, by its id.
#[derive(Clone, Copy)]
struct Found<'held> {
    card_id: CreditCardId,
    held: &'held HeldCard,
}

fn statements(
    held: &Held,
    query: MonthQuery,
    card: Found<'_>,
) -> Result<CardStatements, PortError> {
    let (card_id, found) = (card.card_id, card.held);
    let bought = purchases(held, query, found.card().card_id());
    let recorded = Recorded::new(
        found.days().changes().to_vec(),
        held.moves.cards.events_of(query.owner(), card_id),
        bought,
    );
    let today = query.today().unwrap_or_else(|| query.month().first());
    let built = of_card(found.card().clone(), recorded, today);
    built.map_err(|error| PortError::Failed(error.into()))
}

fn cards(held: &Held, query: MonthQuery) -> Result<Vec<CardStatements>, PortError> {
    let own = held.moves.cards.owned_by(query.owner());
    let found = own.filter_map(|card_id| {
        let held = held.moves.cards.get(*card_id)?;
        Some(Found {
            card_id: *card_id,
            held,
        })
    });
    let built = found.map(|found| statements(held, query, found));
    built.collect()
}

fn tags(held: &Held, query: MonthQuery) -> Vec<Tag> {
    let every = held.tags.iter();
    let own = every.filter(|(_, tag)| tag.owner == query.owner());
    own.map(|(tag_id, tag)| Tag::new(*tag_id, tag.label.clone()))
        .collect()
}

pub(super) fn of_month(held: &Held, query: MonthQuery) -> Result<Details, PortError> {
    let failed = |error: MoneyError| PortError::Failed(error.into());
    let entries = Entries::new(
        expenses(held, query).map_err(failed)?,
        charges(held, query).map_err(failed)?,
        transfers(held, query),
    );
    let interest = held.moves.cards.interest_of(query.owner());
    let details = Details::new(entries, cards(held, query)?);
    Ok(details.naming(tags(held, query), interest))
}
