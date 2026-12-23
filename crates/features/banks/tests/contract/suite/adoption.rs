//! A typed institution of an older account is adopted as a bank, once.

use muninn_banks::application::{BankRefusal, Banks, PageQuery};
use muninn_banks::domain::BankProfile;
use muninn_core::ids::UserId;

use super::support::{
    Book, Outcome, all, asking, create, edit, known, memory, name, run, sqlite, user,
};

async fn adopted<R: Banks>(
    book: &Book<R>,
    owner: UserId,
    institution: &str,
) -> Result<BankProfile, BankRefusal> {
    book.adopt(asking(owner), institution).await
}

async fn an_unknown_one_is_made_once<R: Banks>(book: &Book<R>, owner: UserId) -> Outcome<()> {
    let first = adopted(book, owner, "  Cooperativa   Azul ").await?;
    let again = adopted(book, owner, "cooperativa azul").await?;
    assert_eq!(first, again);
    assert_eq!(first.name().as_str(), "Cooperativa Azul");
    assert_eq!(first.icon(), None);
    assert_eq!(all(book, owner, PageQuery::default()).await?.len(), 21);
    Ok(())
}

async fn a_renamed_one_keeps_the_link<R: Banks>(book: &Book<R>, owner: UserId) -> Outcome<()> {
    let first = adopted(book, owner, "Cooperativa").await?;
    let renamed = book.rename(edit(&first), name("Nova")?).await?;
    assert_eq!(adopted(book, owner, "Cooperativa").await?, renamed);
    create(book, owner, "Cooperativa").await?;
    assert_eq!(adopted(book, owner, "Cooperativa").await?, renamed);
    Ok(())
}

async fn a_known_name_or_alias_is_the_known_bank<R: Banks>(
    book: &Book<R>,
    owner: UserId,
) -> Outcome<()> {
    let cases = [
        ("itau", "Itaú"),
        ("Itaú Unibanco", "Itaú"),
        ("banco  ITAÚ", "Itaú"),
        ("Banco Inter", "Inter"),
        ("BB", "Banco do Brasil"),
        ("Banco Bradesco", "Bradesco"),
        ("nu bank", "Nubank"),
        ("Nu", "Nubank"),
        ("wise", "Wise"),
    ];
    for (institution, bank) in cases {
        let found = adopted(book, owner, institution).await?;
        assert_eq!(found, known(book, owner, bank).await?, "{institution}");
    }
    assert_eq!(all(book, owner, PageQuery::default()).await?.len(), 20);
    Ok(())
}

async fn a_renamed_known_bank_is_still_found<R: Banks>(
    book: &Book<R>,
    owner: UserId,
) -> Outcome<()> {
    let nubank = known(book, owner, "Nubank").await?;
    let renamed = book.rename(edit(&nubank), name("Roxo")?).await?;
    assert_eq!(adopted(book, owner, "Nubank").await?, renamed);
    Ok(())
}

async fn a_bank_of_the_person_with_the_name_is_taken<R: Banks>(
    book: &Book<R>,
    owner: UserId,
) -> Outcome<()> {
    let mine = create(book, owner, "Minha Coop").await?;
    assert_eq!(adopted(book, owner, "minha coop").await?, mine);
    Ok(())
}

async fn a_long_one_is_cut_to_fifty<R: Banks>(book: &Book<R>, owner: UserId) -> Outcome<()> {
    let long = format!("{} {}", "a".repeat(49), "b".repeat(30));
    let found = adopted(book, owner, &long).await?;
    assert_eq!(found.name().as_str(), "a".repeat(49));
    let other = format!("{} {}", "a".repeat(49), "c".repeat(30));
    assert_eq!(adopted(book, owner, &other).await?, found);
    Ok(())
}

async fn each_person_gets_their_own<R: Banks>(book: &Book<R>, owner: UserId) -> Outcome<()> {
    let hers = adopted(book, owner, "Cooperativa").await?;
    let his = adopted(book, user(), "Cooperativa").await?;
    assert_ne!(hers.key().bank_id(), his.key().bank_id());
    Ok(())
}

async fn two_at_once_make_one<R: Banks>(book: &Book<R>, owner: UserId) -> Outcome<()> {
    let (one, other) = tokio::join!(
        adopted(book, owner, "Cooperativa"),
        adopted(book, owner, "Cooperativa"),
    );
    assert_eq!(one?.key(), other?.key());
    assert_eq!(all(book, owner, PageQuery::default()).await?.len(), 21);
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
    an_unknown_institution_becomes_one_bank => an_unknown_one_is_made_once,
    renaming_an_adopted_bank_keeps_the_link => a_renamed_one_keeps_the_link,
    a_known_name_or_alias_adopts_the_known_bank => a_known_name_or_alias_is_the_known_bank,
    a_renamed_known_bank_is_still_adopted => a_renamed_known_bank_is_still_found,
    a_bank_of_the_same_name_is_adopted => a_bank_of_the_person_with_the_name_is_taken,
    a_long_institution_is_cut_to_fifty_characters => a_long_one_is_cut_to_fifty,
    adoption_is_per_person => each_person_gets_their_own,
    two_adoptions_at_once_make_one_bank => two_at_once_make_one,
);
