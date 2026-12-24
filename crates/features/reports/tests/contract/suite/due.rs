//! The card installments due in a month, next to the purchases dated in it.

use muninn_cards::events::{
    CardCodec, CardDetails, CardEvent, CardLabels, CardName, CreditCard, CreditCardId, CreditLimit,
    Cycle, DayOfMonth, DueDate, Issuer, Ledger, LedgerCodec, LedgerEvent,
};
use muninn_core::Uuid;
use muninn_core::money::{InstallmentCount, InstallmentPlan};
use muninn_entries::events::{
    Amount, CardId, Description, EntryDetails, EntryEvent, EntryId, ExpenseCodec, ExpenseKind,
    PlaceId, Posting, TagId, TagSet,
};
use muninn_reports::adapters::memory::Stream;

use super::balances::section;
use super::support::{Outcome, Person, World, append, both, money, new_id};

impl Person {
    /// A BRL card closing on the 5th and due on the 12th.
    async fn card(&self) -> Outcome<Uuid> {
        let card = new_id();
        let labels = CardLabels::new(CardName::parse("Roxinho")?, Issuer::parse("Inter")?);
        let limit = CreditLimit::new(money(100_000, "BRL")?)?;
        let cycle = Cycle::new(DayOfMonth::new(5)?, DayOfMonth::new(12)?);
        let event = CardEvent::Registered(CardDetails::new(labels, limit, cycle));
        let key = CreditCardId::from(card);
        match &self.world {
            World::Memory(months) => {
                let stream = Stream::new(self.owner, key);
                months.card(stream, "1970-01-01".parse()?, &event);
            }
            World::Sqlite(store) => {
                append::<CreditCard>(store, CardCodec, (self.owner, key, event)).await?;
            }
        }
        Ok(card)
    }

    async fn redated(&self, card: Uuid, change: DueDate) -> Outcome<()> {
        let key = CreditCardId::from(card);
        let event = LedgerEvent::DueDateChanged(change);
        match &self.world {
            World::Memory(months) => months.ledger(Stream::new(self.owner, key), &event),
            World::Sqlite(store) => {
                append::<Ledger>(store, LedgerCodec, (self.owner, key, event)).await?;
            }
        }
        Ok(())
    }

    async fn record(&self, entry: Uuid, event: EntryEvent<ExpenseKind>) -> Outcome<()> {
        let key = EntryId::from(entry);
        match &self.world {
            World::Memory(months) => months.entry(Stream::new(self.owner, key), &event),
            World::Sqlite(store) => {
                let told = (self.owner, key, event);
                append::<muninn_entries::events::Entry<ExpenseKind>>(store, ExpenseCodec, told)
                    .await?;
            }
        }
        Ok(())
    }
}

/// 100 BRL cents on 2026-12-10 in 3 installments on `card`.
fn split(card: Uuid, tags: &[Uuid]) -> Outcome<EntryDetails<ExpenseKind>> {
    let amount = Amount::new(money(100, "BRL")?)?;
    let count = InstallmentCount::new(3).ok_or("count")?;
    let posting = Posting::new(amount, "2026-12-10".parse()?, CardId::from(card))
        .in_installments(InstallmentPlan::of(count));
    let tags = TagSet::new(tags.iter().copied().map(TagId::from))?;
    let description = Description::new(PlaceId::from(Uuid::nil())).tagged(tags);
    Ok(EntryDetails::new(posting, description))
}

/// The total due and the total of the purchases dated in the month.
async fn totals(person: &Person, month: &str) -> Outcome<[i64; 2]> {
    let report = person.month(month).await?;
    Ok(section(&report, "BRL").map_or([0, 0], |found| {
        let due = found.due().total().minor_units();
        [due, found.totals().expenses().minor_units()]
    }))
}

async fn months(person: &Person) -> Outcome<Vec<[i64; 2]>> {
    let mut found = Vec::new();
    for month in ["2026-12", "2027-01", "2027-02", "2027-03", "2027-04"] {
        found.push(totals(person, month).await?);
    }
    Ok(found)
}

async fn each_installment_is_due_in_its_month(world: World) -> Outcome<()> {
    let person = world.person();
    let (card, tag) = (person.card().await?, person.tagged("Casa").await?);
    let entry = new_id();
    let registered = EntryEvent::Registered(split(card, &[tag])?);
    person.record(entry, registered).await?;
    let expected = [[0, 100], [34, 0], [33, 0], [33, 0], [0, 0]];
    assert_eq!(months(&person).await?, expected);
    let january = person.month("2027-01").await?;
    let due = section(&january, "BRL").ok_or("no section")?.due();
    assert_eq!(due.cards().len(), 1);
    assert_eq!(due.cards()[0].amount().minor_units(), 34);
    assert_eq!(due.by_tag().tags()[0].amount().minor_units(), 34);
    assert_eq!(due.by_tag().untagged().minor_units(), 0);
    let stranger = world.person();
    assert_eq!(totals(&stranger, "2027-01").await?, [0, 0]);
    Ok(())
}

async fn a_cut_purchase_and_a_hand_set_due_date_move_what_is_due(world: World) -> Outcome<()> {
    let person = world.person();
    let card = person.card().await?;
    let entry = new_id();
    let whole = split(card, &[])?;
    person
        .record(entry, EntryEvent::Registered(whole.clone()))
        .await?;
    let kept = InstallmentCount::new(2).ok_or("count")?;
    let cut = whole.cancelled_after(kept).ok_or("cut")?;
    person.record(entry, EntryEvent::Amended(cut)).await?;
    let moved = DueDate::new("2027-02-05".parse()?, "2027-03-02".parse()?);
    person.redated(card, moved).await?;
    let expected = [[0, 67], [34, 0], [0, 0], [33, 0], [0, 0]];
    assert_eq!(months(&person).await?, expected);
    person.record(entry, EntryEvent::Voided).await?;
    assert_eq!(months(&person).await?, [[0, 0]; 5]);
    Ok(())
}

#[test]
fn each_installment_is_due_in_the_month_of_its_statement() {
    both(|world| Box::pin(each_installment_is_due_in_its_month(world)));
}

#[test]
fn a_cancellation_and_a_new_due_date_change_what_is_due() {
    both(|world| {
        Box::pin(a_cut_purchase_and_a_hand_set_due_date_move_what_is_due(
            world,
        ))
    });
}
