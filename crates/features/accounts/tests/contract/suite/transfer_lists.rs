//! The order, the filters and the pages of the transfer list.

use muninn_accounts::application::{
    Accounts, Among, Criteria, ListedState, Movements, PageSize, Period, TransferPage,
    TransferQuery, TransferRefusal, Transfers,
};
use muninn_accounts::domain::{AccountKey, BankAccountId, SearchKey, TagId, TransferProfile};
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_shared::ids::UuidV7Ids;

use super::support::{Outcome, day, run, user};
use super::transfer_support::{
    World, annotated, edit, memory_world, pair, request, spec, sqlite_world,
};

const NEWEST: [&str; 3] = ["2026-03-04", "2026-03-03", "2026-03-02"];

/// Three transfers among three accounts: the oldest has a note and a tag.
struct Listed<R, T> {
    world: World<R, T>,
    ana: UserId,
    accounts: [BankAccountId; 3],
    tag: TagId,
}

fn dates(page: &TransferPage) -> Vec<String> {
    let items = page.items().iter();
    items
        .map(|found| found.transfer().details().movement().date().to_string())
        .collect()
}

/// One transfer of one minor unit, to register.
struct Made {
    ends: [BankAccountId; 2],
    date: &'static str,
    note: &'static str,
}

impl<R: Accounts, T: Transfers + Movements> Listed<R, T> {
    async fn new(world: World<R, T>) -> Outcome<Self> {
        let ana = user();
        let [first, second] = pair(&world, ana).await?;
        let [third, _] = pair(&world, ana).await?;
        let tag = world.tags.active(ana);
        Ok(Self {
            world,
            ana,
            accounts: [first, second, third],
            tag,
        })
    }

    async fn make(&self, made: Made) -> Outcome<TransferProfile> {
        let tags: Vec<_> = (!made.note.is_empty())
            .then_some(self.tag)
            .into_iter()
            .collect();
        let details = annotated(&spec(made.ends, 1, made.date)?, made.note, &tags)?;
        let asked = request(self.ana, UuidV7Ids.generate());
        Ok(self.world.transfers.register(asked, details).await?)
    }

    /// Registers the three and answers the oldest.
    async fn filled(&self) -> Outcome<TransferProfile> {
        let [first, second, third] = self.accounts;
        let made = |ends, date, note| Made { ends, date, note };
        let oldest = made([first, second], "2026-03-02", "Aluguel de Março");
        let oldest = self.make(oldest).await?;
        self.make(made([second, third], "2026-03-04", "")).await?;
        self.make(made([third, first], "2026-03-03", "")).await?;
        Ok(oldest)
    }

    async fn dates_of(&self, criteria: Criteria) -> Outcome<Vec<String>> {
        let query = TransferQuery::new(self.ana, criteria);
        Ok(dates(&self.world.transfers.list(query).await?))
    }
}

async fn filtered_by_account_and_tag<R: Accounts, T: Transfers + Movements>(
    world: World<R, T>,
) -> Outcome<()> {
    let listed = Listed::new(world).await?;
    listed.filled().await?;
    let all = Criteria::default();
    let among = all.clone().among(Among::new([listed.accounts[0]], []));
    let tagged = all.clone().among(Among::new([], [listed.tag]));
    let found = [
        listed.dates_of(all).await?,
        listed.dates_of(among).await?,
        listed.dates_of(tagged).await?,
    ];
    assert_eq!(found, [&NEWEST[..], &NEWEST[1..], &NEWEST[2..]]);
    Ok(())
}

async fn filtered_by_day_and_note<R: Accounts, T: Transfers + Movements>(
    world: World<R, T>,
) -> Outcome<()> {
    let listed = Listed::new(world).await?;
    listed.filled().await?;
    let third = Some(day("2026-03-03")?);
    let period = Period::new(third, third).ok_or("period")?;
    let within = Criteria::default().within(period);
    assert_eq!(listed.dates_of(within).await?, NEWEST[1..2]);
    let searched = Criteria::default().matching(SearchKey::parse("  MARCO "));
    assert_eq!(listed.dates_of(searched).await?, NEWEST[2..]);
    Ok(())
}

async fn paged<R: Accounts, T: Transfers + Movements>(world: World<R, T>) -> Outcome<()> {
    let listed = Listed::new(world).await?;
    listed.filled().await?;
    let size = PageSize::new(2).ok_or("size")?;
    let query = TransferQuery::new(listed.ana, Criteria::default()).sized(size);
    let page = listed.world.transfers.list(query.clone()).await?;
    assert_eq!(dates(&page), NEWEST[..2]);
    let after = query.after(page.next());
    let rest = listed.world.transfers.list(after).await?;
    assert_eq!(dates(&rest), NEWEST[2..]);
    assert_eq!(rest.next(), None);
    Ok(())
}

async fn voided_apart<R: Accounts, T: Transfers + Movements>(world: World<R, T>) -> Outcome<()> {
    let listed = Listed::new(world).await?;
    let oldest = listed.filled().await?;
    listed.world.transfers.void(edit(&oldest)).await?;
    let active = listed.dates_of(Criteria::default()).await?;
    assert_eq!(active, NEWEST[..2]);
    let voided = listed.dates_of(Criteria::new(ListedState::Voided)).await?;
    assert_eq!(voided, NEWEST[2..]);
    Ok(())
}

async fn both_states<R: Accounts, T: Transfers + Movements>(world: World<R, T>) -> Outcome<()> {
    let listed = Listed::new(world).await?;
    let oldest = listed.filled().await?;
    listed.world.transfers.void(edit(&oldest)).await?;
    let both = listed.dates_of(Criteria::new(ListedState::All)).await?;
    assert_eq!(both, NEWEST);
    Ok(())
}

async fn of_one_account<R: Accounts, T: Transfers + Movements>(world: World<R, T>) -> Outcome<()> {
    let listed = Listed::new(world).await?;
    listed.filled().await?;
    let third = listed.accounts[2];
    let query = TransferQuery::new(listed.ana, Criteria::default());
    let transfers = &listed.world.transfers;
    let key = AccountKey::new(listed.ana, third);
    let found = transfers.list_of_account(key, query.clone()).await?;
    assert_eq!(dates(&found), NEWEST[..2]);
    let stranger = AccountKey::new(user(), third);
    let refused = transfers.list_of_account(stranger, query).await;
    assert!(matches!(refused, Err(TransferRefusal::Unknown)));
    Ok(())
}

macro_rules! on_both {
    ($($name:ident),+) => {
        mod memory {
            use super::*;
            $(#[test]
            fn $name() {
                run(super::$name(memory_world())).unwrap().unwrap();
            })+
        }
        mod sqlite {
            use super::*;
            $(#[test]
            fn $name() {
                run(super::$name(sqlite_world().unwrap())).unwrap().unwrap();
            })+
        }
    };
}

on_both!(
    filtered_by_account_and_tag,
    filtered_by_day_and_note,
    paged,
    voided_apart,
    both_states,
    of_one_account
);
