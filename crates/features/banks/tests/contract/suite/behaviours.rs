//! Creating and changing a bank.

use muninn_banks::application::{BankRefusal, Banks, Edit, WriteError};
use muninn_banks::domain::{BankError, BankLabel, BankProfile, BankState};
use muninn_core::icon::Icon;
use muninn_core::ids::UserId;

use super::support::{Book, NOW, Outcome, create, edit, memory, name, request, run, sqlite, user};

async fn created_and_read<R: Banks>(book: &Book<R>, owner: UserId) -> Outcome<()> {
    let made = create(book, owner, "  Banco   X ").await?;
    let found = book.get(request(owner, made.key().bank_id())).await?;
    assert_eq!(found, made);
    assert_eq!(found.name().as_str(), "Banco X");
    assert_eq!(found.known(), None);
    Ok(())
}

async fn names_and_ids_are_unique<R: Banks>(book: &Book<R>, owner: UserId) -> Outcome<()> {
    let made = create(book, owner, "Banco Ágil").await?;
    let same = create(book, owner, "banco agil").await;
    assert!(matches!(
        same,
        Err(BankRefusal::Write(WriteError::NameTaken))
    ));
    an_id_is_used_once(book, owner, &made).await?;
    create(book, user(), "Banco Ágil").await?;
    Ok(())
}

async fn an_id_is_used_once<R: Banks>(
    book: &Book<R>,
    owner: UserId,
    made: &BankProfile,
) -> Outcome<()> {
    let label = BankLabel::new(name("Other")?, None);
    let again = book
        .create(request(owner, made.key().bank_id()), label)
        .await;
    assert!(matches!(
        again,
        Err(BankRefusal::Write(WriteError::IdTaken))
    ));
    Ok(())
}

async fn renamed_to_a_taken_name<R: Banks>(book: &Book<R>, owner: UserId) -> Outcome<()> {
    let made = create(book, owner, "Mine").await?;
    let refused = book.rename(edit(&made), name("Nubank")?).await;
    assert!(matches!(
        refused,
        Err(BankRefusal::Write(WriteError::NameTaken))
    ));
    let unchanged = book.rename(edit(&made), name("Mine")?).await?;
    assert_eq!(unchanged.version(), made.version());
    Ok(())
}

async fn redrawn_archived_and_back<R: Banks>(book: &Book<R>, owner: UserId) -> Outcome<()> {
    let made = create(book, owner, "Mine").await?;
    let icon = Some(Icon::parse("wallet")?);
    let drawn = book.change_icon(edit(&made), icon).await?;
    assert_eq!(drawn.icon(), icon);
    archived_and_back(book, &drawn).await
}

async fn dated_and_read_back<R: Banks>(book: &Book<R>, archived: &BankProfile) -> Outcome<()> {
    assert_eq!(archived.archived_at(), Some(NOW));
    let key = archived.key();
    let read = book.get(request(key.owner(), key.bank_id())).await?;
    assert_eq!(read, *archived);
    Ok(())
}

async fn brought_back<R: Banks>(book: &Book<R>, archived: &BankProfile) -> Outcome<()> {
    let back = book.unarchive(edit(archived)).await?;
    assert_eq!(back.state(), BankState::Active);
    assert_eq!(back.archived_at(), None);
    Ok(())
}

async fn archived_and_back<R: Banks>(book: &Book<R>, drawn: &BankProfile) -> Outcome<()> {
    let archived = book.archive(edit(drawn)).await?;
    assert_eq!(archived.state(), BankState::Archived);
    dated_and_read_back(book, &archived).await?;
    let twice = book.archive(edit(&archived)).await;
    assert!(matches!(
        twice,
        Err(BankRefusal::State(BankError::AlreadyArchived))
    ));
    brought_back(book, &archived).await
}

async fn a_stale_change_is_refused<R: Banks>(book: &Book<R>, owner: UserId) -> Outcome<()> {
    let made = create(book, owner, "Mine").await?;
    book.rename(edit(&made), name("Theirs")?).await?;
    let stale = Edit::new(request(owner, made.key().bank_id()), made.version());
    let refused = book.archive(stale).await;
    assert!(matches!(
        refused,
        Err(BankRefusal::Write(WriteError::Stale))
    ));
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
    a_created_bank_is_read_back => created_and_read,
    a_name_and_an_id_are_used_once_per_person => names_and_ids_are_unique,
    a_rename_to_a_taken_name_is_refused => renamed_to_a_taken_name,
    a_bank_is_redrawn_archived_and_brought_back => redrawn_archived_and_back,
    a_change_to_an_older_version_is_refused => a_stale_change_is_refused,
);
