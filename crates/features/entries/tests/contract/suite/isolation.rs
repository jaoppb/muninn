//! The isolation contract of `muninn-core` on tags, and what only SQLite can show.

use muninn_core::event_store::{Cause, StreamVersion};
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::testing::isolation::{Subject, check};
use muninn_entries::adapters::sqlite::SqliteTags;
use muninn_entries::application::{Edit, PageQuery, TagBook, TagRefusal, Tags};
use muninn_entries::domain::{Name, TagId, TagKey, TagProfile};
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::read_models::Selection;

use super::support::{book, create, memory, request, run, sqlite, store, user};

struct Book<R>(TagBook<R>);

impl<R: Tags> Subject for Book<R> {
    type Key = TagId;
    type Answer = Result<TagProfile, String>;

    async fn create(&self, owner: UserId) -> Result<TagId, Cause> {
        let tag = create(&self.0, owner, "Casa").await?;
        Ok(tag.key().tag_id())
    }

    fn missing(&self) -> TagId {
        UuidV7Ids.generate()
    }

    async fn read(&self, actor: UserId, record: TagId) -> Result<Self::Answer, Cause> {
        Ok(answer(self.0.get(TagKey::new(actor, record)).await))
    }

    async fn change(&self, actor: UserId, record: TagId) -> Result<Self::Answer, Cause> {
        let found = self.0.get(TagKey::new(actor, record)).await;
        let seen = found.map_or(StreamVersion::FIRST, |tag| tag.version());
        let edit = Edit::new(request(actor, record), seen);
        let name = Name::parse(&UuidV7Ids.next_uuid().to_string())?;
        Ok(answer(self.0.rename(edit, name).await))
    }

    async fn list(&self, actor: UserId) -> Result<Vec<TagId>, Cause> {
        let page = self.0.list(actor, PageQuery::default()).await?;
        Ok(page.items().iter().map(|tag| tag.key().tag_id()).collect())
    }
}

fn answer(result: Result<TagProfile, TagRefusal>) -> Result<TagProfile, String> {
    result.map_err(|refusal| refusal.to_string())
}

#[test]
fn tags_in_memory_keep_to_themselves() {
    let outcome = run(check(&Book(memory()), user(), user()));
    outcome.unwrap().unwrap();
}

#[test]
fn tags_on_sqlite_keep_to_themselves() {
    let outcome = run(check(&Book(sqlite().unwrap()), user(), user()));
    outcome.unwrap().unwrap();
}

#[test]
fn a_rebuild_gives_the_same_tags() {
    let store = store().unwrap();
    let tags = book(SqliteTags::new(store.clone()));
    let ana = user();
    run(async {
        let casa = create(&tags, ana, "Casa").await.unwrap();
        let seen = Edit::new(request(ana, casa.key().tag_id()), casa.version());
        tags.archive(seen).await.unwrap();
        create(&tags, ana, "Lazer").await.unwrap();
        let before = tags.list(ana, PageQuery::default()).await.unwrap();
        store.rebuild(&Selection::All).await.unwrap();
        let after = tags.list(ana, PageQuery::default()).await.unwrap();
        assert_eq!(after, before);
    })
    .unwrap();
}
