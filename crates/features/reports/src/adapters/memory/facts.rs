//! The facts of a month, summed from the entries held.

use std::collections::BTreeMap;

use muninn_cards::events::CreditCardId;
use muninn_core::Uuid;
use muninn_core::money::{Currency, Money, MoneyError};

use super::Held;
use crate::adapters::changes::Posted;
use crate::application::{MonthQuery, PortError};
use crate::domain::{
    Account, AccountFacts, AccountId, CardTotals, Counted, DueCharge, Month, MonthFacts, Tag,
    TagFacts, TagId, Totals,
};

fn failed(error: MoneyError) -> PortError {
    PortError::Failed(error.into())
}

/// The owner's entries.
fn owned(held: &Held, query: MonthQuery) -> impl Iterator<Item = &Posted> {
    let entries = held.entries.values();
    let entries = entries.filter(move |entry| entry.owner == query.owner());
    entries.map(|entry| &entry.posted)
}

fn within(month: Month, posted: &Posted) -> bool {
    Month::containing(posted.date()) == month
}

fn summed<'posted>(
    zero: Money,
    entries: impl Iterator<Item = &'posted Posted>,
) -> Result<Money, MoneyError> {
    let mut entries = entries;
    entries.try_fold(zero, |sum, posted| sum.checked_add(posted.net()))
}

/// What the owner's transfers moved on `account_id`.
fn transferred(
    held: &Held,
    query: MonthQuery,
    account_id: AccountId,
) -> impl Iterator<Item = &Posted> {
    let transfers = held.moves.transfers.values();
    let transfers = transfers.filter(move |transfer| transfer.owner == query.owner());
    let legs = transfers.flat_map(|transfer| transfer.legs.iter());
    legs.filter(move |leg| leg.account() == Some(account_id))
}

/// What the owner's statement payments took from `account_id`.
fn settled(held: &Held, query: MonthQuery, account_id: AccountId) -> impl Iterator<Item = &Posted> {
    let payments = held.moves.payments.values();
    let payments = payments.filter(move |payment| payment.owner == query.owner());
    let posted = payments.map(|payment| &payment.posted);
    posted.filter(move |posted| posted.account() == Some(account_id))
}

/// The totals of the entries, none without entries.
fn activity<'posted>(
    zero: Totals,
    entries: impl Iterator<Item = &'posted Posted>,
) -> Result<Option<Totals>, MoneyError> {
    let mut entries = entries.peekable();
    if entries.peek().is_none() {
        return Ok(None);
    }
    let totals = entries.try_fold(zero, |sum, posted| sum.moved(posted.net()));
    totals.map(Some)
}

/// What moved the balance: the entries from the opening date on, before the month and in it.
fn counted(entries: &[&Posted], account: &Account, month: Month) -> Result<Counted, MoneyError> {
    let zero = Money::new(0, account.currency());
    let opened = account.opening().date();
    let since = entries
        .iter()
        .copied()
        .filter(|found| found.date() >= opened);
    let before = since.clone().filter(|found| found.date() < month.first());
    let inside = since.filter(|found| within(month, found));
    Ok(Counted::new(summed(zero, before)?, summed(zero, inside)?))
}

fn account_facts(
    held: &Held,
    query: MonthQuery,
    account_id: AccountId,
) -> Result<Option<AccountFacts>, MoneyError> {
    let found = held.accounts.get(&account_id);
    let Some(account) = found.filter(|account| account.owner == query.owner()) else {
        return Ok(None);
    };
    let month = query.month();
    let found = Account::new(account_id, account.label.clone(), account.opening);
    let entries = owned(held, query).filter(|posted| posted.account() == Some(account_id));
    let entries: Vec<&Posted> = entries.collect();
    let dated = entries.iter().copied();
    let dated = dated.filter(|posted| within(month, posted));
    let totals = activity(Totals::zero(found.currency()), dated)?;
    let moved = entries
        .iter()
        .copied()
        .chain(transferred(held, query, account_id))
        .chain(settled(held, query, account_id));
    let counted = counted(&moved.collect::<Vec<_>>(), &found, month)?;
    Ok(Some(AccountFacts::new(found, totals, counted)))
}

/// Which tag, none for the untagged entries, in which currency.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct TagKey {
    currency: Currency,
    tag: Option<TagId>,
}

type ByTag = BTreeMap<TagKey, Totals>;

fn add(sums: &mut ByTag, key: TagKey, signed: Money) -> Result<(), MoneyError> {
    let sum = sums.entry(key);
    let sum = sum.or_insert_with(|| Totals::zero(key.currency));
    *sum = sum.moved(signed)?;
    Ok(())
}

fn add_entry(sums: &mut ByTag, posted: &Posted) -> Result<(), MoneyError> {
    let signed = posted.net();
    let currency = signed.currency();
    let mut tags: Vec<_> = posted.tags().iter().copied().map(Some).collect();
    if tags.is_empty() {
        tags.push(None);
    }
    let mut tags = tags.into_iter();
    tags.try_for_each(|tag| add(sums, TagKey { currency, tag }, signed))
}

fn by_tag(held: &Held, query: MonthQuery) -> Result<ByTag, MoneyError> {
    let mut sums = ByTag::new();
    let mut dated = owned(held, query).filter(|posted| within(query.month(), posted));
    dated.try_for_each(|posted| add_entry(&mut sums, posted))?;
    Ok(sums)
}

#[derive(Debug, Clone, Copy)]
struct TagSum {
    key: TagKey,
    totals: Totals,
}

/// The facts of one tag, none for a tag the owner does not have.
fn named(held: &Held, query: MonthQuery, sum: TagSum) -> Option<TagFacts> {
    let TagSum { key, totals } = sum;
    let Some(tag_id) = key.tag else {
        return Some(TagFacts::new(None, totals));
    };
    let found = held.tags.get(&tag_id);
    let found = found.filter(|tag| tag.owner == query.owner())?;
    let tag = Tag::new(tag_id, found.label.clone());
    Some(TagFacts::new(Some(tag), totals))
}
fn tag_facts(held: &Held, query: MonthQuery) -> Result<Vec<TagFacts>, MoneyError> {
    let sums = by_tag(held, query)?.into_iter();
    let sums = sums.map(|(key, totals)| TagSum { key, totals });
    Ok(sums.filter_map(|sum| named(held, query, sum)).collect())
}

fn accounts(held: &Held, query: MonthQuery) -> Result<Vec<AccountFacts>, MoneyError> {
    let ids = held.accounts.keys();
    let facts = ids.map(|account_id| account_facts(held, query, *account_id));
    let facts: Vec<_> = facts.collect::<Result<_, _>>()?;
    Ok(facts.into_iter().flatten().collect())
}

/// What was charged on cards in the month, per currency, as expenses.
fn charged(held: &Held, query: MonthQuery) -> Result<CardTotals, MoneyError> {
    let mut sums = CardTotals::default();
    let carded = owned(held, query)
        .filter(|posted| posted.account().is_none() && within(query.month(), posted));
    for posted in carded {
        sums.add(posted.net())?;
    }
    Ok(sums)
}

/// The tags of a purchase that the owner still has.
fn tags_of(held: &Held, query: MonthQuery, posted: &Posted) -> Vec<Tag> {
    let tags = posted.tags().iter().filter_map(|tag_id| {
        let found = held.tags.get(tag_id);
        let found = found.filter(|tag| tag.owner == query.owner())?;
        Some(Tag::new(*tag_id, found.label.clone()))
    });
    tags.collect()
}

/// The installments of one purchase due in the month.
fn due_of(
    held: &Held,
    query: MonthQuery,
    posted: &Posted,
) -> Result<Vec<DueCharge>, MoneyError> {
    let carded = posted.card();
    let found = carded.and_then(|carded| {
        let card_id = CreditCardId::from(Uuid::from(carded.card()));
        let found = held.moves.cards.get(card_id);
        let found = found.filter(|card| card.owner() == query.owner())?;
        Some((found.card(), found.days()))
    });
    let Some((card, days)) = found else {
        return Ok(Vec::new());
    };
    let parts = days.due_in(posted, query.month())?;
    let tags = tags_of(held, query, posted);
    let charge = |part| DueCharge::new(card.clone(), part, tags.clone());
    Ok(parts.into_iter().map(charge).collect())
}

/// The card installments of the owner due in the month.
fn due(held: &Held, query: MonthQuery) -> Result<Vec<DueCharge>, MoneyError> {
    let found = owned(held, query).map(|posted| due_of(held, query, posted));
    let found: Vec<_> = found.collect::<Result<_, _>>()?;
    Ok(found.into_iter().flatten().collect())
}

pub(super) fn of_month(held: &Held, query: MonthQuery) -> Result<MonthFacts, PortError> {
    let overlapping = owned(held, query)
        .filter(|posted| within(query.month(), posted) && posted.tags().len() > 1)
        .map(|posted| posted.signed().currency())
        .collect();
    let accounts = accounts(held, query).map_err(failed)?;
    let tags = tag_facts(held, query).map_err(failed)?;
    let cards = charged(held, query).map_err(failed)?;
    let facts = MonthFacts::new(accounts, tags, overlapping).with_cards(cards);
    let facts = facts.with_due(due(held, query).map_err(failed)?);
    Ok(facts.with_details(super::details::of_month(held, query)?))
}
