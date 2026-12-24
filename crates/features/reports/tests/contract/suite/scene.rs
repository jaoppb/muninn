//! One person with a card, told to the fake and to SQLite.

use muninn_banks::events::{
    Bank, BankCodec, BankDetails, BankEvent, BankId as SavedBankId, BankLabel, BankName,
};
use muninn_cards::events::{
    BankId, CardBank, CardCodec, CardDetails, CardEvent, CardLabels, CardName, Carry, CreditCard,
    CreditCardId, CreditLimit, Cycle, DayOfMonth, Funding, LedgerEvent, PayingAccountId, Payment,
    PaymentId, PaymentKey, Settlement,
};
use muninn_core::Uuid;
use muninn_core::ids::UserId;
use muninn_core::money::{InstallmentCount, InstallmentPlan, InstallmentRefund};
use muninn_entries::events::{
    Amount, CardId, CounterpartyId, Description, EntryDetails, EntryEvent, EntryId, ExpenseKind,
    InterestChoice, InterestCodec, InterestEvent, InterestId, PaymentMethod, Posting, TagId,
    TagSet,
};
use muninn_entries::events::{
    Entry, ExpenseCodec, RefundCodec, RefundDetails, RefundEvent, RefundId, RefundTerms, Refunds,
    Registration,
};
use muninn_reports::adapters::memory::{Dated, Stream};
use muninn_reports::domain::{Method, MonthReport, Section};
use muninn_shared::store::Store;

use super::balances::section;
use super::support::{Outcome, Person, TOLD, World, append, money, new_id, opening};

/// One person with an account, a card closing on the 10th and due on the 20th, and the tags.
pub(super) struct Scene {
    pub(super) person: Person,
    account: Uuid,
    pub(super) card: Uuid,
    pub(super) bank: Uuid,
    pub(super) tags: [Uuid; 3],
}

/// A card at the bank `bank`.
pub(super) fn registration(bank: Uuid) -> Outcome<CardDetails> {
    let bank = CardBank::new(BankId::from(bank));
    let labels = CardLabels::new(CardName::parse("Nu")?, bank);
    let limit = CreditLimit::new(money(100_000, "BRL")?)?;
    let cycle = Cycle::new(DayOfMonth::new(10)?, DayOfMonth::new(20)?);
    Ok(CardDetails::new(labels, limit, cycle))
}

pub(super) async fn tell_bank(person: &Person, bank: Uuid, event: BankEvent) -> Outcome<()> {
    let key = SavedBankId::from(bank);
    match &person.world {
        World::Memory(months) => months.bank(Stream::new(person.owner, key).dated(TOLD), &event),
        World::Sqlite(store) => {
            append::<Bank>(store, BankCodec, (person.owner, key, event)).await?;
        }
    }
    Ok(())
}

/// Makes a bank of `person` called `name`.
pub(super) async fn banks_at(person: &Person, name: &str) -> Outcome<Uuid> {
    let bank = new_id();
    let label = BankLabel::new(BankName::parse(name)?, None);
    let event = BankEvent::Created(BankDetails::new(label, None));
    tell_bank(person, bank, event).await?;
    Ok(bank)
}

async fn register(person: &Person, card: Uuid, bank: Uuid) -> Outcome<()> {
    let event = CardEvent::Registered(registration(bank)?.into());
    tell(person, card, event).await
}

pub(super) async fn tell(person: &Person, card: Uuid, event: CardEvent) -> Outcome<()> {
    let key = CreditCardId::from(card);
    match &person.world {
        World::Memory(months) => {
            let stream = Stream::new(person.owner, key).dated(TOLD);
            months.card(stream, Dated::new("1970-01-01".parse()?, &event));
        }
        World::Sqlite(store) => {
            append::<CreditCard>(store, CardCodec, (person.owner, key, event)).await?;
        }
    }
    Ok(())
}

async fn choose(person: &Person, tag: Uuid) -> Outcome<()> {
    let event = InterestEvent::TagChosen(TagId::from(tag));
    match &person.world {
        World::Memory(months) => months.interest(person.owner, event),
        World::Sqlite(store) => {
            let key = InterestId::from(Uuid::from(person.owner));
            append::<InterestChoice>(store, InterestCodec, (person.owner, key, event)).await?;
        }
    }
    Ok(())
}

pub(super) async fn scene(world: World) -> Outcome<Scene> {
    let person = world.person();
    let account = person
        .open("Conta", opening(10_000, "BRL", "2026-01-01")?)
        .await?;
    let card = new_id();
    let bank = banks_at(&person, "Nubank").await?;
    register(&person, card, bank).await?;
    let tags = [
        person.tagged("A").await?,
        person.tagged("B").await?,
        person.tagged("Juros").await?,
    ];
    choose(&person, tags[2]).await?;
    Ok(Scene {
        person,
        account,
        card,
        bank,
        tags,
    })
}

fn detail(
    (minor_units, date): (i64, &str),
    source: impl Into<muninn_entries::events::PaidFrom>,
    tags: &[Uuid],
) -> Outcome<EntryDetails<ExpenseKind>> {
    let amount = Amount::new(money(minor_units, "BRL")?)?;
    let posting = Posting::new(amount, date.parse()?, source);
    let tags = TagSet::new(tags.iter().copied().map(TagId::from))?;
    let counterparty: CounterpartyId<ExpenseKind> = new_id().into();
    let description = Description::new(counterparty).tagged(tags);
    Ok(EntryDetails::new(posting, description))
}

pub(super) fn refunded(
    (minor_units, date): (i64, &str),
    rule: InstallmentRefund,
) -> Outcome<RefundDetails> {
    let amount = Amount::new(money(minor_units, "BRL")?)?;
    Ok(RefundDetails::new(
        amount,
        date.parse()?,
        RefundTerms::new(rule, None),
    ))
}

async fn stored(store: &Store, told: (UserId, EntryId, EntryEvent<ExpenseKind>)) -> Outcome<()> {
    append::<Entry<ExpenseKind>>(store, ExpenseCodec, told).await
}

impl Scene {
    async fn record(&self, details: EntryDetails<ExpenseKind>) -> Outcome<()> {
        self.told(EntryId::from(new_id()), EntryEvent::Registered(details))
            .await
    }

    async fn told(&self, key: EntryId, event: EntryEvent<ExpenseKind>) -> Outcome<()> {
        match &self.person.world {
            World::Memory(months) => months.entry(Stream::new(self.person.owner, key), &event),
            World::Sqlite(store) => stored(store, (self.person.owner, key, event)).await?,
        }
        Ok(())
    }

    pub(super) async fn buys(&self, spent: (i64, &str), tags: &[Uuid]) -> Outcome<()> {
        let source = CardId::from(self.card);
        self.record(detail(spent, source, tags)?).await
    }

    /// A purchase on the card, to refund later.
    pub(super) async fn bought(
        &self,
        spent: (i64, &str),
        tags: &[Uuid],
        count: u16,
    ) -> Outcome<(Uuid, EntryDetails<ExpenseKind>)> {
        let count = InstallmentCount::new(count).ok_or("installments")?;
        let found = detail(spent, CardId::from(self.card), tags)?;
        let posting = found
            .posting()
            .in_installments(InstallmentPlan::over(count));
        let details = EntryDetails::new(posting, found.description().clone());
        let entry = new_id();
        let event = EntryEvent::Registered(details.clone());
        self.told(EntryId::from(entry), event).await?;
        Ok((entry, details))
    }

    pub(super) async fn amends(
        &self,
        entry: Uuid,
        details: EntryDetails<ExpenseKind>,
    ) -> Outcome<()> {
        self.told(EntryId::from(entry), EntryEvent::Amended(details))
            .await
    }

    pub(super) async fn refunds(&self, entry: Uuid, event: RefundEvent) -> Outcome<()> {
        let key = EntryId::from(entry);
        match &self.person.world {
            World::Memory(months) => months.refund(Stream::new(self.person.owner, key), &event),
            World::Sqlite(store) => {
                let told = (self.person.owner, key, event);
                append::<Refunds>(store, RefundCodec, told).await?;
            }
        }
        Ok(())
    }

    /// Refunds `entry` with `(amount, date)`, by `rule`, and answers the refund's id.
    pub(super) async fn refund(
        &self,
        entry: Uuid,
        (minor_units, date): (i64, &str),
        rule: InstallmentRefund,
    ) -> Outcome<RefundId> {
        let refund = RefundId::from(new_id());
        let details = refunded((minor_units, date), rule)?;
        let registration = Registration::new(refund, CardId::from(self.card), details);
        self.refunds(entry, RefundEvent::Registered(registration))
            .await?;
        Ok(refund)
    }

    pub(super) async fn buys_over(&self, spent: (i64, &str), plan: InstallmentPlan) -> Outcome<()> {
        let found = detail(spent, CardId::from(self.card), &[])?;
        let posting = found.posting().in_installments(plan);
        let description = found.description().clone();
        self.record(EntryDetails::new(posting, description)).await
    }

    pub(super) async fn archives_the_card(&self) -> Outcome<()> {
        tell(&self.person, self.card, CardEvent::Archived).await
    }

    pub(super) async fn pays_by_pix(&self, minor_units: i64, date: &str) -> Outcome<()> {
        let source = muninn_entries::events::AccountId::from(self.account);
        let found = detail((minor_units, date), source, &[])?;
        let posting = *found.posting();
        let description = found.description().clone();
        let description = description.paid_with(Some(PaymentMethod::Pix))?;
        self.record(EntryDetails::new(posting, description)).await
    }

    /// Pays the statement closing on `closing`, carrying `(covered, line)`.
    pub(super) async fn settles(
        &self,
        (closing, date): (&str, &str),
        (minor_units, carry): (i64, Option<(i64, i64)>),
    ) -> Outcome<Uuid> {
        let payment = new_id();
        let key = PaymentKey::new(PaymentId::from(payment), closing.parse()?);
        let account = PayingAccountId::from(self.account);
        let funding = Funding::new(account, date.parse()?);
        let carry = match carry {
            Some((covered, line)) => Some(Carry::new(money(covered, "BRL")?, money(line, "BRL")?)),
            None => None,
        };
        let settlement = Settlement::new(money(minor_units, "BRL")?, carry);
        let event = LedgerEvent::PaymentRecorded(Payment::new(key, funding, settlement));
        self.person.ledger(self.card, event).await?;
        Ok(payment)
    }

    pub(super) async fn march(&self) -> Outcome<MonthReport> {
        self.person.month("2026-03").await
    }
}

pub(super) fn brl(report: &MonthReport) -> Outcome<&Section> {
    Ok(section(report, "BRL").ok_or("no section")?)
}

pub(super) fn spent_by_tag(found: &Section, tag: Uuid) -> Option<i64> {
    let tags = found.by_tag().tags().iter();
    let mut tags = tags.filter(|row| Uuid::from(row.tag().tag_id()) == tag);
    Some(tags.next()?.totals().expenses().minor_units())
}

pub(super) fn left_by_tag(found: &Section, tag: Uuid) -> Option<i64> {
    let tags = found.detail().left().by_tag().tags().iter();
    let mut tags = tags.filter(|row| Uuid::from(row.tag().tag_id()) == tag);
    Some(tags.next()?.amount().minor_units())
}

pub(super) fn methods(found: &[muninn_reports::domain::MethodAmount]) -> Vec<(Method, i64)> {
    let rows = found.iter();
    rows.map(|row| (row.method(), row.amount().minor_units()))
        .collect()
}

pub(super) fn cards(found: &[muninn_reports::domain::CardAmount]) -> Vec<i64> {
    found.iter().map(|row| row.amount().minor_units()).collect()
}
