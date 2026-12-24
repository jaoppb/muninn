//! The entry events a scenario records.

use muninn_core::Uuid;
use muninn_entries::events::{
    Amount, CounterpartyId, Description, EntryDetails, EntryEvent, EntryKind, Posting, TagId,
    TagSet,
};

use super::support::{Outcome, money, new_id};

/// The values of an entry: what, on which account, with which tags.
#[derive(Debug, Clone)]
pub(super) struct Spec {
    pub(super) minor_units: i64,
    pub(super) currency: &'static str,
    pub(super) date: &'static str,
    pub(super) account: Uuid,
}

fn details<K: EntryKind>(spec: &Spec, tags: &[Uuid]) -> Outcome<EntryDetails<K>>
where
    CounterpartyId<K>: From<Uuid>,
{
    let amount = Amount::new(money(spec.minor_units, spec.currency)?)?;
    let posting = Posting::new(
        amount,
        spec.date.parse()?,
        muninn_entries::events::AccountId::from(spec.account),
    );
    let tags = TagSet::new(tags.iter().copied().map(TagId::from))?;
    let counterparty: CounterpartyId<K> = new_id().into();
    Ok(EntryDetails::new(
        posting,
        Description::new(counterparty).tagged(tags),
    ))
}

/// An entry of `minor_units` BRL.
pub(super) const fn spec(minor_units: i64, date: &'static str, account: Uuid) -> Spec {
    Spec {
        minor_units,
        currency: "BRL",
        date,
        account,
    }
}

/// What happens to an entry.
#[derive(Debug, Clone, Copy)]
pub(super) enum Act<'spec> {
    Register(&'spec Spec, &'spec [Uuid]),
    Amend(&'spec Spec, &'spec [Uuid]),
    Void,
}

pub(super) fn event<K: EntryKind>(act: Act<'_>) -> Outcome<EntryEvent<K>>
where
    CounterpartyId<K>: From<Uuid>,
{
    Ok(match act {
        Act::Register(spec, tags) => EntryEvent::Registered(details(spec, tags)?),
        Act::Amend(spec, tags) => EntryEvent::Amended(details(spec, tags)?),
        Act::Void => EntryEvent::Voided,
    })
}
