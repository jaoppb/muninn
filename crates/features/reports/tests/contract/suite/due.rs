//! The card installments due in a month, next to the purchases dated in it.

use muninn_cards::events::{
    BankId, CardBank, CardCodec, CardDetails, CardEvent, CardLabels, CardName, CreditCard,
    CreditCardId, CreditLimit, Cycle, DayOfMonth, DueDate, Ledger, LedgerCodec, LedgerEvent,
};
use muninn_core::Uuid;
use muninn_core::event_store::Aggregate;
use muninn_core::ids::UserId;
use muninn_core::money::{InstallmentCount, InstallmentPlan};
use muninn_entries::events::{
    Amount, CardId, Description, Entry, EntryDetails, EntryEvent, EntryId, ExpenseCodec,
    ExpenseKind, PlaceId, Posting, TagId, TagSet,
};
use muninn_reports::adapters::memory::{Dated, MemoryMonths, Stream};
use muninn_shared::store::Store;

use super::balances::section;
use super::scene::banks_at;
use super::support::{Outcome, Person, TOLD, World, append, both, money, new_id};

type Told<A> = (UserId, <A as Aggregate>::Identity, <A as Aggregate>::Event);

fn told_card(months: &MemoryMonths, owner: UserId, told: (Uuid, &CardEvent)) -> Outcome<()> {
    let (card, event) = told;
    let stream = Stream::new(owner, CreditCardId::from(card)).at(TOLD);
    months.card(stream, Dated::new("1970-01-01".parse()?, event));
    Ok(())
}

async fn to_card(store: &Store, told: Told<CreditCard>) -> Outcome<()> {
    append::<CreditCard>(store, CardCodec, told).await
}

async fn to_ledger(store: &Store, told: Told<Ledger>) -> Outcome<()> {
    append::<Ledger>(store, LedgerCodec, told).await
}

async fn to_entry(store: &Store, told: Told<Entry<ExpenseKind>>) -> Outcome<()> {
    append::<Entry<ExpenseKind>>(store, ExpenseCodec, told).await
}

/// A BRL card closing on the 5th and due on the 12th.
fn registration(bank: Uuid) -> Outcome<CardEvent> {
    let bank = CardBank::new(BankId::from(bank));
    let labels = CardLabels::new(CardName::parse("Roxinho")?, bank);
    let limit = CreditLimit::new(money(100_000, "BRL")?)?;
    let cycle = Cycle::new(DayOfMonth::new(5)?, DayOfMonth::new(12)?);
    let details = CardDetails::new(labels, limit, cycle);
    Ok(CardEvent::Registered(details.into()))
}

impl Person {
    async fn card(&self) -> Outcome<Uuid> {
        let bank = banks_at(self, "Inter").await?;
        let (card, event) = (new_id(), registration(bank)?);
        match &self.world {
            World::Memory(months) => told_card(months, self.owner, (card, &event))?,
            World::Sqlite(store) => to_card(store, (self.owner, card.into(), event)).await?,
        }
        Ok(card)
    }

    async fn redated(&self, card: Uuid, change: DueDate) -> Outcome<()> {
        let key = CreditCardId::from(card);
        let event = LedgerEvent::DueDateChanged(change);
        match &self.world {
            World::Memory(months) => months.ledger(Stream::new(self.owner, key).at(TOLD), &event),
            World::Sqlite(store) => to_ledger(store, (self.owner, key, event)).await?,
        }
        Ok(())
    }

    async fn record(&self, entry: Uuid, event: EntryEvent<ExpenseKind>) -> Outcome<()> {
        let key = EntryId::from(entry);
        match &self.world {
            World::Memory(months) => months.entry(Stream::new(self.owner, key).at(TOLD), &event),
            World::Sqlite(store) => to_entry(store, (self.owner, key, event)).await?,
        }
        Ok(())
    }
}

/// 100 BRL cents on 2026-12-10 in 3 installments on `card`.
fn split(card: Uuid, tags: &[Uuid]) -> Outcome<EntryDetails<ExpenseKind>> {
    let amount = Amount::new(money(100, "BRL")?)?;
    let count = InstallmentCount::new(3).ok_or("count")?;
    let posting = Posting::new(amount, "2026-12-10".parse()?, CardId::from(card))
        .in_installments(InstallmentPlan::over(count));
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

/// Each card, tag and untagged figure due in January.
async fn assert_january(person: &Person) -> Outcome<()> {
    let january = person.month("2027-01").await?;
    let due = section(&january, "BRL").ok_or("no section")?.due();
    let cards = due.cards().iter();
    let cards: Vec<_> = cards.map(|card| card.amount().minor_units()).collect();
    let tags = due.by_tag().tags().iter();
    let tags: Vec<_> = tags.map(|tag| tag.amount().minor_units()).collect();
    let untagged = due.by_tag().untagged().minor_units();
    assert_eq!((cards, tags, untagged), (vec![34], vec![34], 0));
    Ok(())
}

async fn each_installment_is_due_in_its_month(world: World) -> Outcome<()> {
    let person = world.person();
    let (card, tag) = (person.card().await?, person.tagged("Casa").await?);
    let registered = EntryEvent::Registered(split(card, &[tag])?);
    person.record(new_id(), registered).await?;
    let expected = [[0, 100], [34, 0], [33, 0], [33, 0], [0, 0]];
    assert_eq!(months(&person).await?, expected);
    assert_january(&person).await?;
    assert_nothing_due(&world.person()).await
}

async fn assert_nothing_due(person: &Person) -> Outcome<()> {
    assert_eq!(months(person).await?, [[0, 0]; 5]);
    Ok(())
}

/// Registers a purchase in 3 installments and cancels the last one.
async fn cut_to_two(person: &Person, entry: Uuid, card: Uuid) -> Outcome<()> {
    let whole = split(card, &[])?;
    let kept = InstallmentCount::new(2).ok_or("count")?;
    let cut = whole.cancelled_after(kept).ok_or("cut")?;
    person.record(entry, EntryEvent::Registered(whole)).await?;
    person.record(entry, EntryEvent::Amended(cut)).await
}

async fn a_cut_purchase_and_a_hand_set_due_date_move_what_is_due(world: World) -> Outcome<()> {
    let person = world.person();
    let (card, entry) = (person.card().await?, new_id());
    cut_to_two(&person, entry, card).await?;
    let moved = DueDate::new("2027-02-05".parse()?, "2027-03-02".parse()?);
    person.redated(card, moved).await?;
    let expected = [[0, 67], [34, 0], [0, 0], [33, 0], [0, 0]];
    assert_eq!(months(&person).await?, expected);
    person.record(entry, EntryEvent::Voided).await?;
    assert_nothing_due(&person).await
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
