//! The isolation contract of `muninn-core` on transfers.

use muninn_accounts::application::{
    Accounts, Criteria, Movements, TransferQuery, TransferRefusal, Transfers,
};
use muninn_accounts::domain::{TransferId, TransferKey, TransferProfile};
use muninn_core::event_store::{Cause, StreamVersion};
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::testing::isolation::{Subject, check};
use muninn_shared::ids::UuidV7Ids;

use super::support::{run, user};
use super::transfer_support::{World, memory_world, pair, request, spec, sqlite_world};

struct Transferred<R, T>(World<R, T>);

fn answer(result: Result<TransferProfile, TransferRefusal>) -> Result<TransferProfile, String> {
    result.map_err(|refusal| refusal.to_string())
}

impl<R: Accounts, T: Transfers + Movements> Subject for Transferred<R, T> {
    type Key = TransferId;
    type Answer = Result<TransferProfile, String>;

    async fn create(&self, owner: UserId) -> Result<TransferId, Cause> {
        let ends = pair(&self.0, owner).await?;
        let transfer_id: TransferId = UuidV7Ids.generate();
        let details = spec(ends, 1, "2026-03-02")?;
        let asked = request(owner, transfer_id);
        self.0.transfers.register(asked, details).await?;
        Ok(transfer_id)
    }

    fn missing(&self) -> TransferId {
        UuidV7Ids.generate()
    }

    async fn read(&self, actor: UserId, record: TransferId) -> Result<Self::Answer, Cause> {
        let key = TransferKey::new(actor, record);
        Ok(answer(self.0.transfers.get(key).await))
    }

    async fn change(&self, actor: UserId, record: TransferId) -> Result<Self::Answer, Cause> {
        let key = TransferKey::new(actor, record);
        let found = self.0.transfers.get(key).await;
        let seen = found.map_or(StreamVersion::FIRST, |found| found.version());
        let edit = muninn_accounts::application::TransferEdit::new(request(actor, record), seen);
        Ok(answer(self.0.transfers.void(edit).await))
    }

    async fn list(&self, actor: UserId) -> Result<Vec<TransferId>, Cause> {
        let query = TransferQuery::new(actor, Criteria::default());
        let page = self.0.transfers.list(query).await?;
        let ids = page.items().iter();
        Ok(ids.map(|found| found.key().transfer_id()).collect())
    }
}

#[test]
fn transfers_in_memory_keep_to_themselves() {
    let outcome = run(check(&Transferred(memory_world()), user(), user()));
    outcome.unwrap().unwrap();
}

#[test]
fn transfers_on_sqlite_keep_to_themselves() {
    let world = sqlite_world().unwrap();
    let outcome = run(check(&Transferred(world), user(), user()));
    outcome.unwrap().unwrap();
}
