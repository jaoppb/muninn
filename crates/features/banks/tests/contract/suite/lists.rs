//! A to Z, searched, filtered and paged.

use muninn_banks::application::{Banks, Filter, PageQuery};
use muninn_banks::domain::BankState;
use muninn_core::ids::UserId;
use muninn_core::text::SearchKey;

use super::support::{
    Book, Outcome, all, create, edit, known, memory, names, run, sized, sqlite, user,
};

async fn listed_a_to_z<R: Banks>(book: &Book<R>, owner: UserId) -> Outcome<()> {
    create(book, owner, "Ágora").await?;
    let found = names(&all(book, owner, sized(3)).await?);
    assert_eq!(found.len(), 21);
    assert_eq!(found[..3], ["Ágora", "Banco do Brasil", "Banco Pan"]);
    assert_eq!(found.last().map(String::as_str), Some("XP"));
    Ok(())
}

async fn searched_ignoring_case_and_accents<R: Banks>(
    book: &Book<R>,
    owner: UserId,
) -> Outcome<()> {
    let query = PageQuery::default().searching(SearchKey::parse("ITA"));
    assert_eq!(names(&all(book, owner, query).await?), ["Itaú"]);
    let query = sized(1).searching(SearchKey::parse("banco"));
    let found = names(&all(book, owner, query).await?);
    assert_eq!(found, ["Banco do Brasil", "Banco Pan"]);
    Ok(())
}

async fn filtered_by_state<R: Banks>(book: &Book<R>, owner: UserId) -> Outcome<()> {
    let neon = known(book, owner, "Neon").await?;
    book.archive(edit(&neon)).await?;
    let archived = PageQuery::default().filtered(Filter::Only(BankState::Archived));
    assert_eq!(names(&all(book, owner, archived).await?), ["Neon"]);
    let active = PageQuery::default().filtered(Filter::Only(BankState::Active));
    assert_eq!(all(book, owner, active).await?.len(), 19);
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
    banks_are_listed_a_to_z_across_pages => listed_a_to_z,
    a_search_matches_part_of_a_name => searched_ignoring_case_and_accents,
    a_list_shows_the_state_asked_for => filtered_by_state,
);
