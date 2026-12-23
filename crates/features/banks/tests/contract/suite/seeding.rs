//! The known banks of a person are made on first use, once each.

use muninn_banks::application::{BankRefusal, Banks, PageQuery, WriteError};
use muninn_core::ids::UserId;

use super::support::{
    Book, Outcome, all, create, edit, known, memory, name, request, run, sqlite, user,
};

async fn seeded_once<R: Banks>(book: &Book<R>, owner: UserId) -> Outcome<()> {
    let first = all(book, owner, PageQuery::default()).await?;
    let again = all(book, owner, PageQuery::default()).await?;
    assert_eq!(first.len(), 20);
    assert_eq!(first, again);
    assert!(first.iter().all(|bank| bank.known().is_some()));
    Ok(())
}

async fn renamed_and_archived_stay<R: Banks>(book: &Book<R>, owner: UserId) -> Outcome<()> {
    let nubank = known(book, owner, "Nubank").await?;
    let renamed = book.rename(edit(&nubank), name("Roxo")?).await?;
    assert_eq!(renamed.known(), nubank.known());
    let inter = known(book, owner, "Inter").await?;
    book.archive(edit(&inter)).await?;
    none_is_made_again(book, owner).await
}

async fn none_is_made_again<R: Banks>(book: &Book<R>, owner: UserId) -> Outcome<()> {
    let found = all(book, owner, PageQuery::default()).await?;
    assert_eq!(found.len(), 20);
    assert!(found.iter().all(|bank| bank.name().as_str() != "Nubank"));
    Ok(())
}

async fn a_known_name_is_taken_before_the_first_list<R: Banks>(
    book: &Book<R>,
    owner: UserId,
) -> Outcome<()> {
    let refused = create(book, owner, "nubank").await;
    assert!(matches!(
        refused,
        Err(BankRefusal::Write(WriteError::NameTaken))
    ));
    assert_eq!(all(book, owner, PageQuery::default()).await?.len(), 20);
    Ok(())
}

/// A person who freed a known name and used it again is not given a second bank of that name.
async fn a_used_name_is_skipped<R: Banks>(book: &Book<R>, owner: UserId) -> Outcome<()> {
    let wise = known(book, owner, "Wise").await?;
    book.rename(edit(&wise), name("Old Wise")?).await?;
    create(book, owner, "Wise").await?;
    assert_eq!(all(book, owner, PageQuery::default()).await?.len(), 21);
    Ok(())
}

async fn a_seeded_bank_is_read_before_any_list<R: Banks>(
    book: &Book<R>,
    owner: UserId,
) -> Outcome<()> {
    let [nubank, ..] = muninn_banks::domain::KnownBank::all() else {
        return Err("no catalogue".into());
    };
    let found = book.get(request(owner, nubank.seeded_id(owner))).await?;
    assert_eq!(found.name().as_str(), "Nubank");
    Ok(())
}

async fn concurrent_first_uses_seed_once<R: Banks>(book: &Book<R>, owner: UserId) -> Outcome<()> {
    let (one, other) = tokio::join!(
        all(book, owner, PageQuery::default()),
        all(book, owner, PageQuery::default()),
    );
    assert_eq!(one?.len(), 20);
    assert_eq!(other?.len(), 20);
    Ok(())
}

macro_rules! on_both {
    ($($test:ident => $check:ident),+ $(,)?) => {$(
        #[test]
        fn $test() {
            run($check(&memory(), user())).unwrap().unwrap();
            run($check(&sqlite().unwrap(), user())).unwrap().unwrap();
        }
    )+};
}

on_both!(
    a_person_with_no_banks_sees_the_known_ones_made_once => seeded_once,
    a_renamed_or_archived_known_bank_is_not_made_again => renamed_and_archived_stay,
    the_name_of_a_known_bank_is_taken => a_known_name_is_taken_before_the_first_list,
    a_known_bank_whose_name_is_in_use_is_skipped => a_used_name_is_skipped,
    a_known_bank_can_be_read_before_any_list => a_seeded_bank_is_read_before_any_list,
    two_first_uses_at_once_make_each_bank_once => concurrent_first_uses_seed_once,
);
