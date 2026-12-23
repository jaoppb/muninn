//! What both repositories must do with the icon of a bank account.

use muninn_accounts::application::{
    AccountBalance, AccountRefusal, Accounts, Edit, PageQuery, WriteError,
};
use muninn_accounts::domain::{BankAccountId, Icon};
use muninn_core::event_store::{Cause, StreamVersion};
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::testing::isolation::{Subject, check};
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::read_models::Selection;

use super::support::{
    Book, Ledger, Outcome, asking, book, details, edit, ensure, memory, request, run, seen, sqlite,
    store, user,
};
use muninn_accounts::adapters::sqlite::SqliteAccounts;

fn icon(key: &str) -> Option<Icon> {
    Icon::parse(key).ok()
}

async fn drawn<R: Accounts>(
    book: &Book<R>,
    owner: UserId,
    icon: Option<Icon>,
) -> Outcome<AccountBalance> {
    let account_id: BankAccountId = UuidV7Ids.generate();
    let details = details("Conta")?.drawn(icon);
    Ok(book.open(request(owner, account_id), details).await?)
}

fn icon_of(found: &AccountBalance) -> Option<Icon> {
    found.profile().account().details().icon()
}

async fn an_icon_is_kept_from_the_opening<R: Accounts>(book: Book<R>) -> Outcome<()> {
    let starred = drawn(&book, user(), icon("star")).await?;
    ensure!(icon_of(&starred) == icon("star"), "not answered")?;
    ensure!(
        book.get(seen(starred.profile().key())).await? == starred,
        "not stored"
    )?;
    let plain = drawn(&book, user(), None).await?;
    ensure!(
        icon_of(&book.get(seen(plain.profile().key())).await?).is_none(),
        "an icon appeared"
    )
}

async fn an_icon_is_changed_and_cleared<R: Accounts>(book: Book<R>) -> Outcome<()> {
    let first = drawn(&book, user(), None).await?;
    let key = first.profile().key();
    let gifted = book.change_icon(edit(&first), icon("gift")).await?;
    ensure!(icon_of(&gifted) == icon("gift"), "not changed")?;
    ensure!(book.get(seen(key)).await? == gifted, "not stored")?;
    let cleared = book.change_icon(edit(&gifted), None).await?;
    ensure!(icon_of(&cleared).is_none(), "not cleared")?;
    ensure!(book.get(seen(key)).await? == cleared, "not stored cleared")
}

async fn the_same_icon_records_nothing<R: Accounts>(book: Book<R>) -> Outcome<()> {
    let first = drawn(&book, user(), icon("gift")).await?;
    let same = book.change_icon(edit(&first), icon("gift")).await?;
    ensure!(same == first, "an identical icon changed it")?;
    ensure!(
        book.get(seen(first.profile().key())).await? == first,
        "something was recorded"
    )
}

async fn an_archived_account_can_change_its_icon<R: Accounts>(book: Book<R>) -> Outcome<()> {
    let first = drawn(&book, user(), None).await?;
    let archived = book.archive(edit(&first)).await?;
    let changed = book.change_icon(edit(&archived), icon("pet")).await?;
    ensure!(icon_of(&changed) == icon("pet"), "not changed")?;
    ensure!(
        book.get(seen(first.profile().key())).await? == changed,
        "not stored"
    )
}

async fn a_stale_change_of_icon_is_refused<R: Accounts>(book: Book<R>) -> Outcome<()> {
    let first = drawn(&book, user(), None).await?;
    book.change_icon(edit(&first), icon("pet")).await?;
    let stale = book.change_icon(edit(&first), icon("gas")).await;
    ensure!(
        matches!(stale, Err(AccountRefusal::Write(WriteError::Stale))),
        "a stale change went through"
    )
}

struct Drawing<R>(Book<R>);

impl<R: Accounts> Subject for Drawing<R> {
    type Key = BankAccountId;
    type Answer = Result<AccountBalance, String>;

    async fn create(&self, owner: UserId) -> Result<BankAccountId, Cause> {
        let found = drawn(&self.0, owner, icon("star")).await?;
        Ok(found.profile().key().account_id())
    }

    fn missing(&self) -> BankAccountId {
        UuidV7Ids.generate()
    }

    async fn read(&self, actor: UserId, record: BankAccountId) -> Result<Self::Answer, Cause> {
        let found = self.0.get(request(actor, record)).await;
        Ok(found.map_err(|refusal| refusal.to_string()))
    }

    async fn change(&self, actor: UserId, record: BankAccountId) -> Result<Self::Answer, Cause> {
        let found = self.0.get(request(actor, record)).await;
        let seen = found.map_or(StreamVersion::FIRST, |found| found.profile().version());
        let change = Edit::new(request(actor, record), seen);
        let changed = self.0.change_icon(change, icon("gas")).await;
        Ok(changed.map_err(|refusal| refusal.to_string()))
    }

    async fn list(&self, actor: UserId) -> Result<Vec<BankAccountId>, Cause> {
        let page = self.0.list(asking(actor), PageQuery::default()).await?;
        let ids = page.items().iter();
        Ok(ids
            .map(|found| found.profile().key().account_id())
            .collect())
    }
}

async fn a_person_cannot_read_or_change_anothers_icon<R: Accounts>(book: Book<R>) -> Outcome<()> {
    Ok(check(&Drawing(book), user(), user()).await?)
}

macro_rules! contract {
    ($($behaviour:ident)+) => {
        mod in_memory {
            use super::*;
            $(#[test]
            fn $behaviour() {
                run(super::$behaviour(memory())).unwrap().unwrap();
            })+
        }
        mod on_sqlite {
            use super::*;
            $(#[test]
            fn $behaviour() {
                let book = sqlite().unwrap();
                run(super::$behaviour(book)).unwrap().unwrap();
            })+
        }
    };
}

contract!(
    an_icon_is_kept_from_the_opening
    an_icon_is_changed_and_cleared
    the_same_icon_records_nothing
    an_archived_account_can_change_its_icon
    a_stale_change_of_icon_is_refused
    a_person_cannot_read_or_change_anothers_icon
);

async fn kept_across_a_rebuild(store: muninn_shared::store::Store) -> Outcome<()> {
    let accounts = book(SqliteAccounts::new(store.clone()), Ledger::default());
    let ana = user();
    let first = drawn(&accounts, ana, icon("star")).await?;
    accounts.change_icon(edit(&first), icon("gas")).await?;
    drawn(&accounts, ana, None).await?;
    let before = accounts.list(asking(ana), PageQuery::default()).await?;
    store.rebuild(&Selection::All).await?;
    let after = accounts.list(asking(ana), PageQuery::default()).await?;
    ensure!(after == before, "the rebuild changed the icons")
}

#[test]
fn a_rebuild_keeps_the_icons_of_accounts() {
    let store = store().unwrap();
    run(kept_across_a_rebuild(store)).unwrap().unwrap();
}
