//! What every implementation of `Users` and `Sessions` must do, isolation between users included.

use muninn_core::calendar::Instant;
use muninn_core::event_store::EventContext;
use muninn_core::ids::{CorrelationId, IdGenerator as _};
use muninn_identity::adapters::memory::MemoryIdentity;
use muninn_identity::application::{
    NewUser, PasswordChange, RegisterError, Rehash, Sessions, Users, Verified,
};
use muninn_identity::domain::{
    CsrfToken, PasswordHash, Session, SessionKeys, TokenDigest, UserProfile,
};
use muninn_shared::ids::UuidV7Ids;

use super::support::{Outcome, email, hash, new_user, run, sqlite};

fn keys(digest: TokenDigest) -> SessionKeys {
    SessionKeys::new(digest, CsrfToken::new([7; 32]))
}

fn correlation() -> CorrelationId {
    UuidV7Ids.generate()
}

async fn registered<R: Users>(repository: &R, address: &str) -> Outcome<UserProfile> {
    let user = new_user(address, address)?;
    repository.register(user).await?;
    let found = repository.by_email(&email(address)?).await?;
    Ok(found.ok_or("not found")?)
}

/// A session of `user`, whose stored hash is their email, under a digest of `byte`.
async fn signed_in<R: Sessions>(
    repository: &R,
    user: &UserProfile,
    byte: u8,
) -> Outcome<TokenDigest> {
    let digest = TokenDigest::new([byte; 32]);
    let session = Session::open(user.user_id(), keys(digest), Instant::from_unix_millis(10));
    let stored = hash(user.registered().email().as_str());
    let opened = repository.open(Verified::new(session, stored)).await?;
    opened.then_some(digest).ok_or_else(|| "not opened".into())
}

async fn stored<R: Users>(repository: &R, user: &UserProfile) -> Outcome<Option<PasswordHash>> {
    Ok(repository.password_of(user.user_id()).await?)
}

async fn a_user_is_found_by_id_and_email<R: Users>(repository: R) -> Outcome<()> {
    assert!(!repository.any().await?);
    let ana = registered(&repository, "ana@example.org").await?;
    assert!(repository.any().await?);
    found_by_id(&repository, &ana).await
}

async fn found_by_id<R: Users>(repository: &R, ana: &UserProfile) -> Outcome<()> {
    let by_id = repository.by_id(ana.user_id()).await?;
    assert_eq!(by_id.as_ref(), Some(ana));
    assert_eq!(ana.version().get().get(), 1);
    untouched(repository, ana).await
}

async fn a_taken_email_or_id_is_refused_and_changes_nothing<R: Users>(
    repository: R,
) -> Outcome<()> {
    let ana = registered(&repository, "ana@example.org").await?;
    let same_email = new_user("ANA@example.org ", "h2")?;
    let same_email = repository.register(same_email).await;
    assert!(matches!(same_email, Err(RegisterError::EmailTaken)));
    same_id_refused(&repository, &ana).await
}

async fn same_id_refused<R: Users>(repository: &R, ana: &UserProfile) -> Outcome<()> {
    let context = EventContext::new(ana.user_id(), Instant::from_unix_millis(2), correlation());
    let again = NewUser::new(ana.registered().clone(), hash("h3"), context);
    assert!(repository.register(again).await.is_err());
    untouched(repository, ana).await
}

async fn a_change_of_password_ends_only_that_users_sessions<R: Users + Sessions>(
    repository: R,
) -> Outcome<()> {
    let (ana, hers) = with_session(&repository, "ana@example.org", 1).await?;
    let (bia, theirs) = with_session(&repository, "bia@example.org", 2).await?;
    change(&repository, &ana).await?;
    ended(&repository, hers).await?;
    kept(&repository, &bia, theirs).await?;
    at_version_two(&repository, &ana).await
}

/// A registered user with a session.
async fn with_session<R: Users + Sessions>(
    repository: &R,
    address: &str,
    byte: u8,
) -> Outcome<(UserProfile, TokenDigest)> {
    let user = registered(repository, address).await?;
    let digest = signed_in(repository, &user, byte).await?;
    Ok((user, digest))
}

/// The other user keeps their session and their password.
async fn kept<R: Users + Sessions>(
    repository: &R,
    user: &UserProfile,
    digest: TokenDigest,
) -> Outcome<()> {
    let found = repository.find(digest).await?.ok_or("gone")?;
    assert_eq!(found.csrf(), CsrfToken::new([7; 32]));
    untouched(repository, user).await
}

async fn change<R: Users>(repository: &R, user: &UserProfile) -> Outcome<()> {
    let context = EventContext::new(user.user_id(), Instant::from_unix_millis(2), correlation());
    let change = PasswordChange::new(user.clone(), hash("new"), context);
    Ok(repository.change_password(change).await?)
}

async fn ended<R: Sessions>(repository: &R, digest: TokenDigest) -> Outcome<()> {
    assert_eq!(repository.find(digest).await?, None);
    Ok(())
}

async fn at_version_two<R: Users>(repository: &R, user: &UserProfile) -> Outcome<()> {
    let after = repository.by_id(user.user_id()).await?;
    assert_eq!(after.map(|user| user.version().get().get()), Some(2));
    Ok(())
}

async fn untouched<R: Users>(repository: &R, user: &UserProfile) -> Outcome<()> {
    let own = hash(user.registered().email().as_str());
    assert_eq!(stored(repository, user).await?, Some(own));
    Ok(())
}

async fn a_session_needs_the_hash_the_password_was_checked_against<R: Users + Sessions>(
    repository: R,
) -> Outcome<()> {
    let ana = registered(&repository, "ana@example.org").await?;
    let digest = TokenDigest::new([9; 32]);
    let session = Session::open(ana.user_id(), keys(digest), Instant::from_unix_millis(10));
    let stale = Verified::new(session, hash("replaced"));
    assert!(!repository.open(stale).await?);
    assert_eq!(repository.find(digest).await?, None);
    Ok(())
}

async fn a_session_is_touched_and_ended<R: Users + Sessions>(repository: R) -> Outcome<()> {
    let ana = registered(&repository, "ana@example.org").await?;
    let digest = signed_in(&repository, &ana, 3).await?;
    repository
        .touch(digest, Instant::from_unix_millis(20))
        .await?;
    touched(&repository, digest).await?;
    repository.end(digest).await?;
    ended(&repository, digest).await
}

async fn touched<R: Sessions>(repository: &R, digest: TokenDigest) -> Outcome<()> {
    let found = repository.find(digest).await?.ok_or("gone")?;
    let times = (found.seen(), found.opened());
    let expected = (Instant::from_unix_millis(20), Instant::from_unix_millis(10));
    assert_eq!(times, expected);
    Ok(())
}

async fn a_rehash_only_replaces_the_hash_it_saw<R: Users>(repository: R) -> Outcome<()> {
    let ana = registered(&repository, "ana@example.org").await?;
    let old = hash("ana@example.org");
    rehashed(
        &repository,
        Rehash::new(ana.user_id(), hash("other"), hash("x")),
    )
    .await?;
    untouched(&repository, &ana).await?;
    rehashed(&repository, Rehash::new(ana.user_id(), old, hash("strong"))).await?;
    assert_eq!(stored(&repository, &ana).await?, Some(hash("strong")));
    Ok(())
}

async fn rehashed<R: Users>(repository: &R, rehash: Rehash) -> Outcome<()> {
    Ok(repository.rehash(rehash).await?)
}

macro_rules! contract {
    ($($name:ident)+) => {
        mod memory {
            use super::*;
            $(#[test]
            fn $name() {
                run(super::$name(MemoryIdentity::default())).unwrap().unwrap();
            })+
        }

        mod sqlite_adapter {
            use super::*;
            $(#[test]
            fn $name() {
                run(super::$name(sqlite().unwrap())).unwrap().unwrap();
            })+
        }
    };
}

contract! {
    a_user_is_found_by_id_and_email
    a_taken_email_or_id_is_refused_and_changes_nothing
    a_change_of_password_ends_only_that_users_sessions
    a_session_needs_the_hash_the_password_was_checked_against
    a_session_is_touched_and_ended
    a_rehash_only_replaces_the_hash_it_saw
}
