//! The isolation contract of `muninn-core` on the list of both kinds.

use muninn_core::event_store::Cause;
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::testing::isolation::{Subject, check};
use muninn_entries::application::{
    Among, Criteria, EntryListing, EntryQuery, EntryRefusal, EntryRepository, ItemRepository,
};
use muninn_entries::domain::{AccountId, EntryId, EntryKey, ExpenseKind, PlaceKind, TagKind};
use muninn_shared::ids::UuidV7Ids;

use super::entry_list_support::{Both, Draft, id_of, memory_both, sqlite_both};
use super::support::{Outcome, ensure, run, user};

struct Listed<R, P, S, Q, T, L> {
    both: Both<R, P, S, Q, T, L>,
}

/// The owner's expense, made with a tag, on a new account.
async fn made<R, P, S, Q, T, L>(
    both: &Both<R, P, S, Q, T, L>,
    owner: UserId,
) -> Outcome<(EntryId, Criteria, AccountId)>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    L: EntryListing,
{
    let account = both.account(owner);
    let tag = both.spent.tag(owner).await?;
    let id: EntryId = UuidV7Ids.generate();
    let draft = Draft {
        owner,
        account,
        counterparty: both.spent.named(owner, &id.to_string()).await?,
        date: "2026-02-01",
        tags: vec![tag],
        note: None,
    };
    both.spent.add(id, &draft).await?;
    let criteria = Criteria::default().among(Among::new([account], [tag]));
    Ok((id, criteria, account))
}

impl<R, P, S, Q, T, L> Subject for Listed<R, P, S, Q, T, L>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    S: Send + Sync,
    Q: Send + Sync,
    T: ItemRepository<Kind = TagKind>,
    L: EntryListing,
{
    type Key = EntryId;
    type Answer = Option<String>;

    async fn create(&self, owner: UserId) -> Result<EntryId, Cause> {
        Ok(made(&self.both, owner).await?.0)
    }

    fn missing(&self) -> EntryId {
        UuidV7Ids.generate()
    }

    async fn read(&self, actor: UserId, record: EntryId) -> Result<Self::Answer, Cause> {
        let query = EntryQuery::new(actor, Criteria::default());
        let page = self.both.list.page(query).await?;
        let found = page.items().iter().find(|one| id_of(one) == record);
        Ok(found.map(|one| format!("{one:?}")))
    }

    async fn change(&self, actor: UserId, record: EntryId) -> Result<Self::Answer, Cause> {
        let key = EntryKey::new(actor, record);
        if let Ok(entry) = self.both.spent.read(key).await {
            self.both.spent.void(&entry).await?;
        }
        self.read(actor, record).await
    }

    async fn list(&self, actor: UserId) -> Result<Vec<EntryId>, Cause> {
        Ok(self
            .both
            .ids(EntryQuery::new(actor, Criteria::default()))
            .await?)
    }
}

/// Another's account and tag filter to nothing, and their account is as a missing one.
async fn foreign_ids_show_nothing<R, P, S, Q, T, L>(both: Both<R, P, S, Q, T, L>) -> Outcome<()>
where
    R: EntryRepository<Kind = ExpenseKind>,
    P: ItemRepository<Kind = PlaceKind>,
    T: ItemRepository<Kind = TagKind>,
    L: EntryListing,
{
    let (ana, bia) = (user(), user());
    let (id, criteria, account) = made(&both, ana).await?;
    made(&both, bia).await?;
    let found = both.ids(EntryQuery::new(ana, criteria.clone())).await?;
    ensure!(found == [id], "hers")?;
    let found = both.ids(EntryQuery::new(bia, criteria)).await?;
    ensure!(found.is_empty(), "not his to filter by")?;
    let query = EntryQuery::new(bia, Criteria::default());
    let theirs = both.list.page_of_account(account, query.clone()).await;
    let missing = UuidV7Ids.generate();
    let absent = both.list.page_of_account(missing, query).await;
    let unknown = |found: &Result<_, EntryRefusal>| matches!(found, Err(EntryRefusal::Unknown));
    ensure!(unknown(&theirs) && unknown(&absent), "404 either way")?;
    let query = EntryQuery::new(ana, Criteria::default());
    let own = both.list.page_of_account(account, query).await?;
    ensure!(own.items().len() == 1, "her account")
}

#[test]
fn the_list_keeps_to_itself_in_memory() {
    let subject = Listed {
        both: memory_both(),
    };
    run(check(&subject, user(), user())).unwrap().unwrap();
}

#[test]
fn the_list_keeps_to_itself_on_sqlite() {
    let subject = Listed {
        both: sqlite_both().unwrap(),
    };
    run(check(&subject, user(), user())).unwrap().unwrap();
}

#[test]
fn foreign_accounts_and_tags_show_nothing_in_memory() {
    run(foreign_ids_show_nothing(memory_both()))
        .unwrap()
        .unwrap();
}

#[test]
fn foreign_accounts_and_tags_show_nothing_on_sqlite() {
    let both = sqlite_both().unwrap();
    run(foreign_ids_show_nothing(both)).unwrap().unwrap();
}
