//! The isolation contract of `muninn-core` on bank accounts.

use muninn_accounts::application::{AccountBalance, AccountRefusal, Accounts, Edit, PageQuery};
use muninn_accounts::domain::{AccountKey, BankAccountId};
use muninn_core::event_store::{Cause, StreamVersion};
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::testing::isolation::{Subject, check};
use muninn_shared::ids::UuidV7Ids;

use super::support::{Book, memory, name, open, request, run, sqlite, user};

struct Accounted<R>(Book<R>);

impl<R: Accounts> Subject for Accounted<R> {
    type Key = BankAccountId;
    type Answer = Result<AccountBalance, String>;

    async fn create(&self, owner: UserId) -> Result<BankAccountId, Cause> {
        let found = open(&self.0, owner, "Conta").await?;
        Ok(found.profile().key().account_id())
    }

    fn missing(&self) -> BankAccountId {
        UuidV7Ids.generate()
    }

    async fn read(&self, actor: UserId, record: BankAccountId) -> Result<Self::Answer, Cause> {
        Ok(answer(self.0.get(AccountKey::new(actor, record)).await))
    }

    async fn change(&self, actor: UserId, record: BankAccountId) -> Result<Self::Answer, Cause> {
        let found = self.0.get(AccountKey::new(actor, record)).await;
        let seen = found.map_or(StreamVersion::FIRST, |found| found.profile().version());
        let edit = Edit::new(request(actor, record), seen);
        let name = name(&UuidV7Ids.next_uuid().to_string())?;
        Ok(answer(self.0.rename(edit, name).await))
    }

    async fn list(&self, actor: UserId) -> Result<Vec<BankAccountId>, Cause> {
        let page = self.0.list(actor, PageQuery::default()).await?;
        let ids = page.items().iter();
        Ok(ids
            .map(|found| found.profile().key().account_id())
            .collect())
    }
}

fn answer(result: Result<AccountBalance, AccountRefusal>) -> Result<AccountBalance, String> {
    result.map_err(|refusal| refusal.to_string())
}

#[test]
fn accounts_in_memory_keep_to_themselves() {
    let outcome = run(check(&Accounted(memory()), user(), user()));
    outcome.unwrap().unwrap();
}

#[test]
fn accounts_on_sqlite_keep_to_themselves() {
    let outcome = run(check(&Accounted(sqlite().unwrap()), user(), user()));
    outcome.unwrap().unwrap();
}
