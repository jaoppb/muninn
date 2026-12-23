//! The isolation contract of `muninn-core` on the list of both kinds.

use muninn_core::event_store::Cause;
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::testing::isolation::{Subject, check};
use muninn_entries::application::{Among, Criteria, EntryQuery, EntryRefusal, ListedKind};
use muninn_entries::domain::{AccountId, EntryId, EntryKey};
use muninn_shared::ids::UuidV7Ids;

use super::entry_list_both::{memory_both, sqlite_both};
use super::entry_list_support::{Draft, Ledger, ids};
use super::support::{Outcome, ensure, run, user};

struct Listed<L>(L);

/// An expense with a tag on a new account of `owner`.
struct Made {
    entry_id: EntryId,
    account: AccountId,
    criteria: Criteria,
}

async fn made<L: Ledger>(ledger: &L, owner: UserId) -> Outcome<Made> {
    let account = ledger.account(owner);
    let tag = ledger.tag(owner).await?;
    let mut draft = Draft::new(owner, account, "2026-02-01");
    draft.counterparty = ledger.named(&draft, &draft.entry_id.to_string()).await?;
    draft.tags = vec![tag];
    ledger.add(&draft).await?;
    Ok(Made {
        entry_id: draft.entry_id,
        account,
        criteria: Criteria::default().among(Among::new([account], [tag])),
    })
}

fn everything(actor: UserId) -> EntryQuery {
    EntryQuery::new(actor, Criteria::default())
}

impl<L: Ledger> Subject for Listed<L> {
    type Key = EntryId;
    type Answer = Option<String>;

    async fn create(&self, owner: UserId) -> Result<EntryId, Cause> {
        Ok(made(&self.0, owner).await?.entry_id)
    }

    fn missing(&self) -> EntryId {
        UuidV7Ids.generate()
    }

    async fn read(&self, actor: UserId, record: EntryId) -> Result<Self::Answer, Cause> {
        let page = self.0.page(everything(actor)).await?;
        let mut items = page.items().iter();
        let found = items.find(|one| one.position().entry_id() == record);
        Ok(found.map(|one| format!("{one:?}")))
    }

    async fn change(&self, actor: UserId, record: EntryId) -> Result<Self::Answer, Cause> {
        let key = EntryKey::new(actor, record);
        self.0.void(ListedKind::Expense, key).await?;
        self.read(actor, record).await
    }

    async fn list(&self, actor: UserId) -> Result<Vec<EntryId>, Cause> {
        ids(&self.0, everything(actor)).await
    }
}

/// Another's account and tag filter to nothing.
async fn foreign_filters_show_nothing<L: Ledger>(ledger: L) -> Outcome<()> {
    let (ana, bia) = (user(), user());
    let hers = made(&ledger, ana).await?;
    made(&ledger, bia).await?;
    let query = EntryQuery::new(ana, hers.criteria.clone());
    ensure!(ids(&ledger, query).await? == [hers.entry_id], "hers")?;
    let query = EntryQuery::new(bia, hers.criteria);
    ensure!(
        ids(&ledger, query).await?.is_empty(),
        "not his to filter by"
    )
}

/// Another's account is as a missing one.
async fn a_foreign_account_is_unknown<L: Ledger>(ledger: L) -> Outcome<()> {
    let (ana, bia) = (user(), user());
    let account = made(&ledger, ana).await?.account;
    let theirs = ledger.page_of_account(account, everything(bia)).await;
    let missing = UuidV7Ids.generate();
    let absent = ledger.page_of_account(missing, everything(bia)).await;
    let unknown = |found: &Result<_, EntryRefusal>| matches!(found, Err(EntryRefusal::Unknown));
    ensure!(unknown(&theirs) && unknown(&absent), "404 either way")?;
    let own = ledger.page_of_account(account, everything(ana)).await?;
    ensure!(own.items().len() == 1, "her account")
}

#[test]
fn the_list_keeps_to_itself_in_memory() {
    let subject = Listed(memory_both());
    run(check(&subject, user(), user())).unwrap().unwrap();
}

#[test]
fn the_list_keeps_to_itself_on_sqlite() {
    let subject = Listed(sqlite_both().unwrap());
    run(check(&subject, user(), user())).unwrap().unwrap();
}

#[test]
fn foreign_accounts_and_tags_show_nothing_in_memory() {
    run(foreign_filters_show_nothing(memory_both()))
        .unwrap()
        .unwrap();
    run(a_foreign_account_is_unknown(memory_both()))
        .unwrap()
        .unwrap();
}

#[test]
fn foreign_accounts_and_tags_show_nothing_on_sqlite() {
    let both = sqlite_both().unwrap();
    run(foreign_filters_show_nothing(both)).unwrap().unwrap();
    let both = sqlite_both().unwrap();
    run(a_foreign_account_is_unknown(both)).unwrap().unwrap();
}
