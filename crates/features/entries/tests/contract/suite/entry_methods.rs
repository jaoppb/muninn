//! How both adapters keep a payment method and filter the list by it.

use muninn_entries::application::{
    AccountFlows, Among, Criteria, EntryQuery, EntryRepository, ItemRepository, ListedKind,
    ListedState, Selection,
};
use muninn_entries::domain::{EntryDetails, EntryKind, MethodKind, PaymentMethod, TagKind};

use super::entry_behaviours::edit;
use super::entry_list_both::{memory_both, sqlite_both};
use super::entry_list_fixture::fixture;
use super::entry_list_support::{Ledger, ids};
use super::entry_support::{World, memory, spent, sqlite};
use super::support::{Outcome, ensure, run};

/// The methods asked for, what else narrows, and the positions in the fixture that must show.
struct Case {
    methods: &'static [Option<MethodKind>],
    selection: Selection,
    shown: &'static [usize],
}

const fn case(methods: &'static [Option<MethodKind>], shown: &'static [usize]) -> Case {
    Case {
        methods,
        selection: Selection::new(None, ListedState::All),
        shown,
    }
}

fn cases() -> [Case; 5] {
    use MethodKind::{Boleto, Cash, Debit, Pix, Ted};
    let active_expenses = Selection::new(Some(ListedKind::Expense), ListedState::Active);
    [
        case(&[Some(Pix)], &[3, 0]),
        case(&[Some(Boleto), Some(Cash), Some(Ted)], &[6, 4, 1]),
        case(&[None], &[7, 5]),
        case(&[Some(Debit), None], &[7, 5, 2]),
        Case {
            methods: &[Some(Pix), None],
            selection: active_expenses,
            shown: &[7, 0],
        },
    ]
}

async fn the_list_filters_by_method<L: Ledger>(ledger: L) -> Outcome<()> {
    let fixture = fixture(&ledger).await?;
    for wanted in cases() {
        let among = Among::default().paying_with(wanted.methods.iter().copied());
        let criteria = Criteria::new(wanted.selection).among(among);
        let found = ids(&ledger, EntryQuery::new(fixture.owner, criteria)).await?;
        let shown = wanted.shown.iter();
        let mut expected: Vec<_> = shown.map(|place| fixture.made[*place].0).collect();
        let mut sorted = found;
        expected.sort();
        sorted.sort();
        ensure!(sorted == expected, format!("{:?}", wanted.methods))?;
    }
    Ok(())
}

fn paid<K: EntryKind>(
    details: &EntryDetails<K>,
    method: PaymentMethod,
) -> Outcome<EntryDetails<K>> {
    let description = details.description().clone().paid_with(Some(method))?;
    Ok(EntryDetails::new(*details.posting(), description))
}

async fn the_method_survives_register_and_amend<R, P, T, F>(world: World<R, P, T, F>) -> Outcome<()>
where
    R: EntryRepository,
    R::Kind: EntryKind<Counterparty = P::Kind>,
    P: ItemRepository,
    T: ItemRepository<Kind = TagKind>,
    F: AccountFlows,
{
    let ana = world.person().await?;
    let plain = spent(ana, 100, "2026-02-01")?;
    let boleto = PaymentMethod::Boleto(Some("2026-02-10".parse()?));
    let made = world.register(ana, paid(&plain, boleto)?).await?;
    let amended = paid(&plain, PaymentMethod::Cash)?;
    world.entries.amend(edit(&made), amended.clone()).await?;
    let read = world.entries.get(made.key()).await?;
    ensure!(
        read.entry().details() == &amended,
        "the last method is read"
    )
}

#[test]
fn the_list_filters_by_method_in_memory() {
    run(the_list_filters_by_method(memory_both()))
        .unwrap()
        .unwrap();
}

#[test]
fn the_list_filters_by_method_on_sqlite() {
    let both = sqlite_both().unwrap();
    run(the_list_filters_by_method(both)).unwrap().unwrap();
}

#[test]
fn the_method_survives_register_and_amend_in_memory() {
    run(the_method_survives_register_and_amend(memory()))
        .unwrap()
        .unwrap();
}

#[test]
fn the_method_survives_register_and_amend_on_sqlite() {
    let world = sqlite().unwrap();
    run(the_method_survives_register_and_amend(world))
        .unwrap()
        .unwrap();
}
