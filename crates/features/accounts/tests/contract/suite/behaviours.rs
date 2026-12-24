//! What both repositories must do with one account.

use muninn_accounts::application::{
    AccountBalance, AccountRefusal, Accounts, Standing, WriteError,
};
use muninn_accounts::domain::{AccountError, AccountKey, AccountState};
use muninn_core::calendar::Instant;

use super::support::{
    Book, Outcome, details, edit, ensure, memory, name, open, opening, request, run, seen, sqlite,
    user,
};

fn archived(result: &Result<AccountBalance, AccountRefusal>) -> Outcome<()> {
    let held = matches!(result, Err(AccountRefusal::State(AccountError::Archived)));
    ensure!(held, "the archived account accepted a change")
}

fn state_of(standing: Option<Standing>) -> Option<AccountState> {
    standing.map(|found| found.state())
}

async fn an_opened_account_reads_back<R: Accounts>(book: Book<R>) -> Outcome<()> {
    let opened = open(&book, user(), "Conta").await?;
    let read = book.get(seen(opened.profile().key())).await?;
    ensure!(read == opened, "not stored")?;
    ensure!(
        read.balance().minor_units() == 1_000,
        "not the opening balance"
    )
}

async fn an_id_is_used_once<R: Accounts>(book: Book<R>) -> Outcome<()> {
    let first = open(&book, user(), "Conta").await?.profile().key();
    for owner in [first.owner(), user()] {
        let again = request(owner, first.account_id());
        let result = book.open(again, details("Outra")?).await;
        let taken = matches!(result, Err(AccountRefusal::Write(WriteError::IdTaken)));
        ensure!(taken, "the id was used twice")?;
    }
    Ok(())
}

async fn a_rename_and_a_correction_are_stored<R: Accounts>(book: Book<R>) -> Outcome<()> {
    let opened = open(&book, user(), "Conta").await?;
    let renamed = book.rename(edit(&opened), name("Nova")?).await?;
    let wanted = opening(-500, "2026-02-01")?;
    let corrected = book.correct_opening(edit(&renamed), wanted).await?;
    let read = book.get(seen(opened.profile().key())).await?;
    ensure!(read == corrected, "not stored")?;
    ensure!(
        read.balance().minor_units() == -500,
        "the balance did not follow"
    )?;
    ensure!(read.profile().version().get().get() == 3, "not two events")
}

async fn the_same_values_again_record_nothing<R: Accounts>(book: Book<R>) -> Outcome<()> {
    let opened = open(&book, user(), "Conta").await?;
    let renamed = book.rename(edit(&opened), name(" Conta ")?).await?;
    let wanted = opening(1_000, "2026-03-01")?;
    let corrected = book.correct_opening(edit(&renamed), wanted).await?;
    ensure!(corrected == opened, "the account changed")?;
    ensure!(
        book.get(seen(opened.profile().key())).await? == opened,
        "an event"
    )
}

async fn an_archived_account_is_readable_and_final<R: Accounts>(book: Book<R>) -> Outcome<()> {
    let opened = open(&book, user(), "Conta").await?;
    let closed = book.archive(edit(&opened)).await?;
    let since = closed.profile().archived_at();
    ensure!(since == Some(Instant::from_unix_millis(1_000)), "not dated")?;
    ensure!(
        book.get(seen(opened.profile().key())).await? == closed,
        "not read"
    )?;
    archived(&book.rename(edit(&closed), name("Nova")?).await)?;
    let wanted = opening(1, "2026-01-01")?;
    archived(&book.correct_opening(edit(&closed), wanted).await)?;
    archived(&book.archive(edit(&closed)).await)
}

async fn a_change_to_an_old_version_is_refused<R: Accounts>(book: Book<R>) -> Outcome<()> {
    let opened = open(&book, user(), "Conta").await?;
    book.rename(edit(&opened), name("Nova")?).await?;
    let results = [
        book.rename(edit(&opened), name("Outra")?).await,
        book.correct_opening(edit(&opened), opening(1, "2026-01-01")?)
            .await,
        book.archive(edit(&opened)).await,
    ];
    let stale = |result: &Result<AccountBalance, AccountRefusal>| {
        matches!(result, Err(AccountRefusal::Write(WriteError::Stale)))
    };
    ensure!(results.iter().all(stale), "a stale change went through")
}

async fn standing_answers_whose_and_whether_open<R: Accounts>(book: Book<R>) -> Outcome<()> {
    let opened = open(&book, user(), "Conta").await?;
    let key = opened.profile().key();
    ensure!(
        state_of(book.standing(key).await?) == Some(AccountState::Open),
        "open"
    )?;
    book.archive(edit(&opened)).await?;
    let state = state_of(book.standing(key).await?);
    ensure!(state == Some(AccountState::Archived), "archived")?;
    let other = AccountKey::new(user(), key.account_id());
    ensure!(book.standing(other).await?.is_none(), "another person's")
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

contract!(
    an_opened_account_reads_back
    an_id_is_used_once
    a_rename_and_a_correction_are_stored
    the_same_values_again_record_nothing
    an_archived_account_is_readable_and_final
    a_change_to_an_old_version_is_refused
    standing_answers_whose_and_whether_open
);
