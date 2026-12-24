//! Statement payments move balances and never totals.

use muninn_cards::events::{
    CreditCardId, Funding, Ledger, LedgerCodec, LedgerEvent, PayingAccountId, Payment, PaymentId,
    PaymentKey, Settlement,
};
use muninn_core::Uuid;
use muninn_reports::domain::Totals;

use super::balances::{balances, section};
use muninn_core::ids::UserId;
use muninn_reports::adapters::memory::Stream;
use muninn_shared::store::Store;

use super::entries::spec;
use super::support::{Outcome, Person, TOLD, World, append, both, money, new_id, opening};

async fn to_ledger(store: &Store, told: (UserId, CreditCardId, LedgerEvent)) -> Outcome<()> {
    append::<Ledger>(store, LedgerCodec, told).await
}

impl Person {
    pub(super) async fn ledger(&self, card: Uuid, event: LedgerEvent) -> Outcome<()> {
        let key = CreditCardId::from(card);
        let stream = Stream::new(self.owner, key).dated(TOLD);
        match &self.world {
            World::Memory(months) => months.ledger(stream, &event),
            World::Sqlite(store) => to_ledger(store, (self.owner, key, event)).await?,
        }
        Ok(())
    }
}

/// Which payment, from which account.
#[derive(Clone, Copy)]
struct Ids {
    payment: Uuid,
    account: Uuid,
}

/// `minor_units` BRL paid on `date`.
fn paid(ids: Ids, minor_units: i64, date: &str) -> Outcome<LedgerEvent> {
    let key = PaymentKey::new(PaymentId::from(ids.payment), date.parse()?);
    let funding = Funding::new(PayingAccountId::from(ids.account), date.parse()?);
    let settlement = Settlement::new(money(minor_units, "BRL")?, None);
    let payment = Payment::new(key, funding, settlement);
    Ok(LedgerEvent::PaymentRecorded(payment))
}

async fn account(person: &Person) -> Outcome<Uuid> {
    let held = opening(1_000, "BRL", "2026-03-01")?;
    let account = person.open("Conta", held).await?;
    person.spends(spec(10, "2026-03-05", account), &[]).await?;
    Ok(account)
}

async fn held(person: &Person, account: Uuid, month: &str) -> Outcome<[i64; 2]> {
    let report = person.month(month).await?;
    match balances(&report, account) {
        Some([Some(start), Some(end)]) => Ok([start, end]),
        _ => Err("no balances".into()),
    }
}

async fn totals(person: &Person) -> Outcome<Totals> {
    let march = person.month("2026-03").await?;
    Ok(section(&march, "BRL").ok_or("no section")?.totals())
}

/// 3.00 paid in March and 0.07 before the account opened, on one card.
async fn two_payments(person: &Person, card: Uuid, account: Uuid) -> Outcome<Uuid> {
    let ids = Ids {
        payment: new_id(),
        account,
    };
    person.ledger(card, paid(ids, 300, "2026-03-10")?).await?;
    let early = Ids {
        payment: new_id(),
        account,
    };
    person.ledger(card, paid(early, 7, "2026-02-10")?).await?;
    Ok(ids.payment)
}

async fn march_and_april(person: &Person, account: Uuid) -> Outcome<[[i64; 2]; 2]> {
    let march = held(person, account, "2026-03").await?;
    Ok([march, held(person, account, "2026-04").await?])
}

async fn paid_without_a_total(world: World) -> Outcome<()> {
    let person = world.person();
    let account = account(&person).await?;
    let before = totals(&person).await?;
    two_payments(&person, new_id(), account).await?;
    let months = march_and_april(&person, account).await?;
    assert_eq!(months, [[1_000, 690], [690, 690]]);
    assert_eq!(totals(&person).await?, before);
    Ok(())
}

async fn voided_moves_back(world: World) -> Outcome<()> {
    let person = world.person();
    let account = account(&person).await?;
    let card = new_id();
    let payment = two_payments(&person, card, account).await?;
    let voided = LedgerEvent::PaymentVoided(PaymentId::from(payment));
    person.ledger(card, voided).await?;
    assert_eq!(held(&person, account, "2026-03").await?, [1_000, 990]);
    Ok(())
}

async fn another_persons_payment(world: World) -> Outcome<()> {
    let person = world.person();
    let account = account(&person).await?;
    let stranger = world.person();
    let ids = Ids {
        payment: new_id(),
        account,
    };
    let event = paid(ids, 300, "2026-03-10")?;
    stranger.ledger(new_id(), event).await?;
    assert_eq!(held(&person, account, "2026-03").await?, [1_000, 990]);
    Ok(())
}

#[test]
fn a_payment_moves_the_balance_and_no_total() {
    both(|world| Box::pin(paid_without_a_total(world)));
}

#[test]
fn a_voided_payment_moves_the_balance_back() {
    both(|world| Box::pin(voided_moves_back(world)));
}

#[test]
fn another_persons_payment_moves_nothing() {
    both(|world| Box::pin(another_persons_payment(world)));
}
