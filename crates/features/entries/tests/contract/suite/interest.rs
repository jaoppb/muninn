//! The tag carried interest counts in, on the fake and on SQLite.

use std::sync::Arc;

use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_entries::adapters::memory_interest::MemoryInterest;
use muninn_entries::adapters::sqlite::{SqliteInterest, SqliteTags};
use muninn_entries::application::{
    Edit, InterestAsking, InterestBook, InterestChoices, PageQuery, TagBook, Tags,
};
use muninn_entries::domain::{Name, TagId, TagKey};
use muninn_shared::ids::UuidV7Ids;

use super::support::{Outcome, book, create, memory, request, run, store, user};

struct Desk<C, T> {
    interest: InterestBook<C, T>,
    tags: Arc<TagBook<T>>,
}

fn desk<C: InterestChoices, T: Tags>(choices: C, tags: TagBook<T>) -> Desk<C, T> {
    let tags = Arc::new(tags);
    let interest = InterestBook::new(choices, Arc::clone(&tags), Arc::new(UuidV7Ids));
    Desk { interest, tags }
}

impl<C: InterestChoices, T: Tags> Desk<C, T> {
    async fn ensure(&self, owner: UserId, name: &str) -> Outcome<TagId> {
        let name = Name::parse(name)?;
        let asking = InterestAsking::new(owner, name, UuidV7Ids.generate());
        Ok(self.interest.ensure(asking).await?)
    }

    async fn names(&self, owner: UserId) -> Outcome<Vec<String>> {
        let page = self.tags.list(owner, PageQuery::default()).await?;
        let names = page.items().iter();
        Ok(names.map(|tag| tag.name().as_str().to_owned()).collect())
    }
}

async fn makes_one_tag_once<C: InterestChoices, T: Tags>(desk: Desk<C, T>) -> Outcome<()> {
    let ana = user();
    let first = desk.ensure(ana, "Juros").await?;
    assert_eq!(desk.ensure(ana, "Interest").await?, first);
    assert_eq!(desk.names(ana).await?, ["Juros"]);
    Ok(())
}

async fn takes_the_persons_own_tag<C: InterestChoices, T: Tags>(desk: Desk<C, T>) -> Outcome<()> {
    let ana = user();
    let own = create(&desk.tags, ana, "juros").await?.key().tag_id();
    assert_eq!(desk.ensure(ana, "Juros").await?, own);
    assert_eq!(desk.names(ana).await?, ["juros"]);
    Ok(())
}

async fn renamed_then_archived<C: InterestChoices, T: Tags>(
    desk: &Desk<C, T>,
    ana: UserId,
    tag_id: TagId,
) -> Outcome<()> {
    let tag = desk.tags.get(TagKey::new(ana, tag_id)).await?;
    let edit = Edit::new(request(ana, tag_id), tag.version());
    let renamed = desk.tags.rename(edit, Name::parse("Banco")?).await?;
    let edit = Edit::new(request(ana, tag_id), renamed.version());
    desk.tags.archive(edit).await?;
    Ok(())
}

async fn keeps_it_renamed_and_archived<C: InterestChoices, T: Tags>(
    desk: Desk<C, T>,
) -> Outcome<()> {
    let ana = user();
    let chosen = desk.ensure(ana, "Juros").await?;
    renamed_then_archived(&desk, ana, chosen).await?;
    assert_eq!(desk.ensure(ana, "Juros").await?, chosen);
    assert_eq!(desk.names(ana).await?, ["Banco"]);
    Ok(())
}

async fn keeps_people_apart<C: InterestChoices, T: Tags>(desk: Desk<C, T>) -> Outcome<()> {
    let (ana, bia) = (user(), user());
    let hers = desk.ensure(ana, "Juros").await?;
    let his = desk.ensure(bia, "Juros").await?;
    assert_ne!(hers, his);
    assert_eq!(desk.ensure(ana, "Juros").await?, hers);
    Ok(())
}

macro_rules! both {
    ($name:ident, $case:ident) => {
        #[test]
        fn $name() {
            run($case(desk(MemoryInterest::default(), memory())))
                .unwrap()
                .unwrap();
            let store = store().unwrap();
            let tags = book(SqliteTags::new(store.clone()));
            run($case(desk(SqliteInterest::new(store), tags)))
                .unwrap()
                .unwrap();
        }
    };
}

both!(a_person_gets_one_interest_tag, makes_one_tag_once);
both!(a_tag_of_that_name_is_taken, takes_the_persons_own_tag);
both!(
    the_choice_outlives_a_rename_and_an_archive,
    keeps_it_renamed_and_archived
);
both!(one_persons_choice_is_not_anothers, keeps_people_apart);
