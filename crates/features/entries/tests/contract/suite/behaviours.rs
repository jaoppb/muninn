//! What both repositories must do with one tag.

use muninn_core::calendar::Instant;
use muninn_core::event_store::StreamVersion;
use muninn_entries::application::{Edit, TagBook, TagRefusal, Tags, WriteError};
use muninn_entries::domain::{Name, TagError, TagProfile, TagState};

use super::support::{Outcome, create, ensure, memory, request, run, sqlite, user};

pub(super) fn edit(tag: &TagProfile) -> Edit {
    let key = tag.key();
    Edit::new(request(key.owner(), key.tag_id()), tag.version())
}

fn name(text: &str) -> Outcome<Name> {
    Ok(Name::parse(text)?)
}

fn name_taken<T>(result: &Result<T, TagRefusal>) -> Outcome<()> {
    let taken = matches!(result, Err(TagRefusal::Write(WriteError::NameTaken)));
    ensure!(taken, "the name was not refused as taken")
}

fn refused_by_state(result: &Result<TagProfile, TagRefusal>, wanted: TagError) -> Outcome<()> {
    let held = matches!(result, Err(TagRefusal::State(error)) if *error == wanted);
    ensure!(held, "the state did not refuse the change")
}

async fn a_name_is_taken_once_per_person<R: Tags>(book: TagBook<R>) -> Outcome<()> {
    let ana = user();
    let tag = create(&book, ana, "Educação").await?;
    name_taken(&create(&book, ana, " educacao ").await)?;
    create(&book, user(), "Educação").await?;
    let archived = book.archive(edit(&tag)).await?;
    name_taken(&create(&book, ana, "EDUCAÇÃO").await)?;
    ensure!(archived.state() == TagState::Archived, "not archived")
}

async fn an_id_is_used_once<R: Tags>(book: TagBook<R>) -> Outcome<()> {
    let first = create(&book, user(), "Casa").await?.key();
    for owner in [first.owner(), user()] {
        let again = request(owner, first.tag_id());
        let result = book.create(again, name("Outra")?).await;
        let taken = matches!(result, Err(TagRefusal::Write(WriteError::IdTaken)));
        ensure!(taken, "the id was used twice")?;
    }
    Ok(())
}

async fn renaming_frees_the_old_name<R: Tags>(book: TagBook<R>) -> Outcome<()> {
    let ana = user();
    let casa = create(&book, ana, "Casa").await?;
    create(&book, ana, "Lazer").await?;
    name_taken(&book.rename(edit(&casa), name("lazer")?).await)?;
    let renamed = book.rename(edit(&casa), name("CASA")?).await?;
    ensure!(renamed.version().get().get() == 2, "a change of case")?;
    let renamed = book.rename(edit(&renamed), name("Lar")?).await?;
    ensure!(book.get(renamed.key()).await? == renamed, "not stored")?;
    create(&book, ana, "Casa").await?;
    Ok(())
}

async fn the_same_name_again_records_nothing<R: Tags>(book: TagBook<R>) -> Outcome<()> {
    let casa = create(&book, user(), "Casa").await?;
    let same = book.rename(edit(&casa), name(" Casa ")?).await?;
    ensure!(same == casa, "the tag changed")?;
    let version = book.get(casa.key()).await?.version();
    ensure!(version == StreamVersion::FIRST, "an event was recorded")
}

async fn a_no_op_archive_or_unarchive_is_refused<R: Tags>(book: TagBook<R>) -> Outcome<()> {
    let casa = create(&book, user(), "Casa").await?;
    let refused = book.unarchive(edit(&casa)).await;
    refused_by_state(&refused, TagError::NotArchived)?;
    let archived = book.archive(edit(&casa)).await?;
    let refused = book.archive(edit(&archived)).await;
    refused_by_state(&refused, TagError::AlreadyArchived)
}

async fn an_archived_tag_can_be_renamed_and_brought_back<R: Tags>(book: TagBook<R>) -> Outcome<()> {
    let casa = create(&book, user(), "Casa").await?;
    let archived = book.archive(edit(&casa)).await?;
    let since = Some(Instant::from_unix_millis(1_000));
    ensure!(archived.archived_at() == since, "not dated")?;
    let renamed = book.rename(edit(&archived), name("Lar")?).await?;
    ensure!(renamed.state() == TagState::Archived, "renaming unarchived")?;
    ensure!(renamed.archived_at() == since, "renaming changed the date")?;
    let back = book.unarchive(edit(&renamed)).await?;
    ensure!(back.state() == TagState::Active, "still archived")?;
    ensure!(back.archived_at().is_none(), "still dated")?;
    ensure!(book.get(casa.key()).await? == back, "not stored")
}

async fn a_change_to_an_old_version_is_refused<R: Tags>(book: TagBook<R>) -> Outcome<()> {
    let casa = create(&book, user(), "Casa").await?;
    book.archive(edit(&casa)).await?;
    let results = [
        book.rename(edit(&casa), name("Casa")?).await,
        book.archive(edit(&casa)).await,
        book.unarchive(edit(&casa)).await,
    ];
    let stale = |result: &Result<TagProfile, TagRefusal>| {
        matches!(result, Err(TagRefusal::Write(WriteError::Stale)))
    };
    ensure!(results.iter().all(stale), "a stale change went through")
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
                run(super::$behaviour(sqlite().unwrap())).unwrap().unwrap();
            })+
        }
    };
}

pub(super) use contract;

contract!(
    a_name_is_taken_once_per_person
    an_id_is_used_once
    renaming_frees_the_old_name
    the_same_name_again_records_nothing
    a_no_op_archive_or_unarchive_is_refused
    an_archived_tag_can_be_renamed_and_brought_back
    a_change_to_an_old_version_is_refused
);
