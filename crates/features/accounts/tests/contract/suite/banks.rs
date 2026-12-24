//! What both repositories must do with the bank of an account.

use muninn_accounts::application::{
    AccountBalance, AccountRefusal, Accounts, LinkedBank, PageQuery,
};
use muninn_accounts::domain::{
    AccountBank, AccountDetails, BankAccountId, BankId, BankState, BankTitle, Institution,
};
use muninn_core::calendar::Instant;
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_shared::ids::UuidV7Ids;

use super::support::{
    Book, Directory, Ledger, Outcome, asking, banked, ensure, name, opening, request, run, seen,
    store, user,
};
use muninn_accounts::adapters::memory::MemoryAccounts;
use muninn_accounts::adapters::sqlite::SqliteAccounts;

fn bank(title: &str) -> LinkedBank {
    LinkedBank::new(UuidV7Ids.generate(), BankTitle::new(title.to_owned()))
}

async fn opened<R: Accounts>(
    book: &Book<R>,
    owner: UserId,
    held_at: AccountBank,
) -> Result<AccountBalance, AccountRefusal> {
    let details = details(held_at).map_err(|_| AccountRefusal::Unknown)?;
    let account_id: BankAccountId = UuidV7Ids.generate();
    book.open(request(owner, account_id), details).await
}

fn details(held_at: AccountBank) -> Outcome<AccountDetails> {
    let opening = opening(1_000, "2026-03-01")?;
    Ok(AccountDetails::new(name("Conta")?, held_at, opening))
}

fn saved(bank_id: BankId) -> AccountBank {
    AccountBank::Saved(bank_id)
}

fn typed(text: &str) -> Outcome<AccountBank> {
    Ok(AccountBank::Institution(Institution::parse(text)?))
}

async fn an_account_is_answered_with_its_bank<R: Accounts>(
    book: Book<R>,
    banks: Directory,
) -> Outcome<()> {
    let ana = user();
    let mine = bank("Cooperativa");
    banks.0.keep(ana, mine.clone());
    let found = opened(&book, ana, saved(mine.bank_id())).await?;
    ensure!(*found.bank() == mine, "not the bank")?;
    let renamed = LinkedBank::new(mine.bank_id(), BankTitle::new("Nova".to_owned()));
    banks.0.keep(ana, renamed.clone());
    let read = book.get(seen(found.profile().key())).await?;
    ensure!(*read.bank() == renamed, "the rename does not show")?;
    let page = book.list(asking(ana), PageQuery::default()).await?;
    ensure!(page.items() == [read], "the list differs")
}

async fn an_unknown_or_anothers_bank_is_refused<R: Accounts>(
    book: Book<R>,
    banks: Directory,
) -> Outcome<()> {
    let theirs = bank("Cooperativa");
    banks.0.keep(user(), theirs.clone());
    let ana = user();
    for bank_id in [theirs.bank_id(), UuidV7Ids.generate()] {
        let refused = opened(&book, ana, saved(bank_id)).await;
        ensure!(
            matches!(refused, Err(AccountRefusal::UnknownBank)),
            "not refused"
        )?;
    }
    let page = book.list(asking(ana), PageQuery::default()).await?;
    ensure!(page.items().is_empty(), "an account was opened")
}

async fn an_archived_bank_takes_no_new_account<R: Accounts>(
    book: Book<R>,
    banks: Directory,
) -> Outcome<()> {
    let ana = user();
    let mine = bank("Cooperativa");
    banks.0.keep(ana, mine.clone());
    let first = opened(&book, ana, saved(mine.bank_id())).await?;
    let since = Instant::from_unix_millis(5);
    banks
        .0
        .keep(ana, mine.clone().standing(BankState::Archived(since)));
    let refused = opened(&book, ana, saved(mine.bank_id())).await;
    ensure!(
        matches!(refused, Err(AccountRefusal::ArchivedBank)),
        "not refused"
    )?;
    let read = book.get(seen(first.profile().key())).await?;
    ensure!(
        read.bank().state() == BankState::Archived(since),
        "the old one"
    )
}

async fn a_typed_institution_is_answered_as_its_bank<R: Accounts>(
    book: Book<R>,
    _banks: Directory,
) -> Outcome<()> {
    let ana = user();
    let first = opened(&book, ana, typed("Cooperativa")?).await?;
    let second = opened(&book, ana, typed("cooperativa")?).await?;
    ensure!(first.bank().title().as_str() == "Cooperativa", "the name")?;
    ensure!(first.bank() == second.bank(), "two banks")?;
    let read = book.get(seen(first.profile().key())).await?;
    ensure!(read == first, "not the same on a read")?;
    let kept = read.profile().account().details().bank() == &typed("Cooperativa")?;
    ensure!(kept, "the opening changed")
}

macro_rules! contract {
    ($($behaviour:ident)+) => {
        mod in_memory {
            use super::*;
            $(#[test]
            fn $behaviour() {
                let banks = Directory::default();
                let book = banked(MemoryAccounts::default(), Ledger::default(), banks.clone());
                run(super::$behaviour(book, banks)).unwrap().unwrap();
            })+
        }
        mod on_sqlite {
            use super::*;
            $(#[test]
            fn $behaviour() {
                let banks = Directory::default();
                let accounts = SqliteAccounts::new(store().unwrap());
                let book = banked(accounts, Ledger::default(), banks.clone());
                run(super::$behaviour(book, banks)).unwrap().unwrap();
            })+
        }
    };
}

contract!(
    an_account_is_answered_with_its_bank
    an_unknown_or_anothers_bank_is_refused
    an_archived_bank_takes_no_new_account
    a_typed_institution_is_answered_as_its_bank
);
