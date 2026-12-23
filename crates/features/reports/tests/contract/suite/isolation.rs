//! The isolation contract of `muninn-core` on the accounts a month lists.

use muninn_core::Uuid;
use muninn_core::event_store::Cause;
use muninn_core::ids::UserId;
use muninn_core::testing::isolation::{Subject, check};
use muninn_reports::domain::{AccountRow, Section};

use super::entries::{Act, Spec};
use super::support::{Outcome, Person, World, memory, new_id, opening, run, sqlite, user};

struct Viewed(World);

impl Viewed {
    fn person(&self, owner: UserId) -> Person {
        Person {
            world: self.0.clone(),
            owner,
        }
    }

    async fn rows(&self, actor: UserId) -> Outcome<Vec<AccountRow>> {
        let report = self.person(actor).month("2026-03").await?;
        let rows = report.sections().iter().flat_map(Section::accounts);
        Ok(rows.cloned().collect())
    }

    /// The actor records an expense naming the account.
    async fn spend(&self, actor: UserId, account: Uuid) -> Outcome<()> {
        let person = self.person(actor);
        let name = new_id().to_string();
        let tag = person.tagged(&name);
        let spec = Spec {
            minor_units: 1,
            currency: "BRL",
            date: "2026-03-02",
            account,
        };
        let tags = [tag.await?];
        person.expense(new_id(), Act::Register(&spec, &tags)).await
    }
}

fn cause(error: Box<dyn std::error::Error + Send + Sync>) -> Cause {
    error
}

impl Subject for Viewed {
    type Key = Uuid;
    type Answer = Option<AccountRow>;

    async fn create(&self, owner: UserId) -> Result<Uuid, Cause> {
        let held = opening(1_000, "BRL", "2026-03-01").map_err(cause)?;
        let account = self
            .person(owner)
            .open("Conta", held)
            .await
            .map_err(cause)?;
        self.spend(owner, account).await.map_err(cause)?;
        Ok(account)
    }

    fn missing(&self) -> Uuid {
        new_id()
    }

    async fn read(&self, actor: UserId, record: Uuid) -> Result<Self::Answer, Cause> {
        let rows = self.rows(actor).await.map_err(cause)?;
        let mut rows = rows.into_iter();
        Ok(rows.find(|row| Uuid::from(row.account().account_id()) == record))
    }

    async fn change(&self, actor: UserId, record: Uuid) -> Result<Self::Answer, Cause> {
        self.spend(actor, record).await.map_err(cause)?;
        self.read(actor, record).await
    }

    async fn list(&self, actor: UserId) -> Result<Vec<Uuid>, Cause> {
        let rows = self.rows(actor).await.map_err(cause)?;
        Ok(rows
            .iter()
            .map(|row| row.account().account_id().into())
            .collect())
    }
}

#[test]
fn months_in_memory_keep_to_themselves() {
    let outcome = run(check(&Viewed(memory()), user(), user()));
    outcome.unwrap().unwrap();
}

#[test]
fn months_on_sqlite_keep_to_themselves() {
    let outcome = run(async {
        let subject = Viewed(sqlite().await?);
        Ok::<_, Box<dyn std::error::Error + Send + Sync>>(check(&subject, user(), user()).await?)
    });
    outcome.unwrap().unwrap();
}
