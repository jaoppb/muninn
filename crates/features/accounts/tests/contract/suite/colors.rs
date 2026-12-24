//! What both repositories must do with the color of a bank account.

use muninn_accounts::application::{
    AccountBalance, AccountRefusal, Accounts, Edit, PageQuery, WriteError,
};
use muninn_accounts::domain::{BankAccountId, Color};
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

fn color(key: &str) -> Option<Color> {
    Color::parse(key).ok()
}

async fn tinted<R: Accounts>(
    book: &Book<R>,
    owner: UserId,
    color: Option<Color>,
) -> Outcome<AccountBalance> {
    let account_id: BankAccountId = UuidV7Ids.generate();
    let details = details("Conta")?.tinted(color);
    Ok(book.open(request(owner, account_id), details).await?)
}

fn color_of(found: &AccountBalance) -> Option<Color> {
    found.profile().account().details().color()
}

async fn a_color_is_kept_from_the_opening<R: Accounts>(book: Book<R>) -> Outcome<()> {
    let teal = tinted(&book, user(), color("teal")).await?;
    ensure!(color_of(&teal) == color("teal"), "not answered")?;
    ensure!(
        book.get(seen(teal.profile().key())).await? == teal,
        "not stored"
    )?;
    let plain = tinted(&book, user(), None).await?;
    ensure!(
        color_of(&book.get(seen(plain.profile().key())).await?).is_none(),
        "a color appeared"
    )
}

async fn a_color_is_changed_and_cleared<R: Accounts>(book: Book<R>) -> Outcome<()> {
    let first = tinted(&book, user(), None).await?;
    let key = first.profile().key();
    let reddened = book.change_color(edit(&first), color("red")).await?;
    ensure!(color_of(&reddened) == color("red"), "not changed")?;
    ensure!(book.get(seen(key)).await? == reddened, "not stored")?;
    let cleared = book.change_color(edit(&reddened), None).await?;
    ensure!(color_of(&cleared).is_none(), "not cleared")?;
    ensure!(book.get(seen(key)).await? == cleared, "not stored cleared")
}

async fn the_same_color_records_nothing<R: Accounts>(book: Book<R>) -> Outcome<()> {
    let first = tinted(&book, user(), color("red")).await?;
    let same = book.change_color(edit(&first), color("red")).await?;
    ensure!(same == first, "an identical color changed it")?;
    ensure!(
        book.get(seen(first.profile().key())).await? == first,
        "something was recorded"
    )
}

async fn an_archived_account_can_change_its_color<R: Accounts>(book: Book<R>) -> Outcome<()> {
    let first = tinted(&book, user(), None).await?;
    let archived = book.archive(edit(&first)).await?;
    let changed = book.change_color(edit(&archived), color("blue")).await?;
    ensure!(color_of(&changed) == color("blue"), "not changed")?;
    ensure!(
        book.get(seen(first.profile().key())).await? == changed,
        "not stored"
    )
}

async fn a_stale_change_of_color_is_refused<R: Accounts>(book: Book<R>) -> Outcome<()> {
    let first = tinted(&book, user(), None).await?;
    book.change_color(edit(&first), color("blue")).await?;
    let stale = book.change_color(edit(&first), color("pink")).await;
    ensure!(
        matches!(stale, Err(AccountRefusal::Write(WriteError::Stale))),
        "a stale change went through"
    )
}

struct Tinting<R>(Book<R>);

impl<R: Accounts> Subject for Tinting<R> {
    type Key = BankAccountId;
    type Answer = Result<AccountBalance, String>;

    async fn create(&self, owner: UserId) -> Result<BankAccountId, Cause> {
        let found = tinted(&self.0, owner, color("teal")).await?;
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
        let changed = self.0.change_color(change, color("pink")).await;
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

async fn a_person_cannot_read_or_change_anothers_color<R: Accounts>(book: Book<R>) -> Outcome<()> {
    Ok(check(&Tinting(book), user(), user()).await?)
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
    a_color_is_kept_from_the_opening
    a_color_is_changed_and_cleared
    the_same_color_records_nothing
    an_archived_account_can_change_its_color
    a_stale_change_of_color_is_refused
    a_person_cannot_read_or_change_anothers_color
);

async fn kept_across_a_rebuild(store: muninn_shared::store::Store) -> Outcome<()> {
    let accounts = book(SqliteAccounts::new(store.clone()), Ledger::default());
    let ana = user();
    let first = tinted(&accounts, ana, color("teal")).await?;
    accounts.change_color(edit(&first), color("pink")).await?;
    tinted(&accounts, ana, None).await?;
    let before = accounts.list(asking(ana), PageQuery::default()).await?;
    store.rebuild(&Selection::All).await?;
    let after = accounts.list(asking(ana), PageQuery::default()).await?;
    ensure!(after == before, "the rebuild changed the colors")
}

#[test]
fn a_rebuild_keeps_the_colors_of_accounts() {
    let store = store().unwrap();
    run(kept_across_a_rebuild(store)).unwrap().unwrap();
}
