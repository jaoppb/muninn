//! Both repositories, a fake hasher that counts, and use cases over them with a manual clock.

use std::error::Error;
use std::future::{Future, ready};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use muninn_core::calendar::Instant;
use muninn_core::event_store::EventContext;
use muninn_core::ids::{CorrelationId, IdGenerator as _, UserId};
use muninn_identity::adapters::OsSecrets;
use muninn_identity::adapters::sqlite::{MIGRATIONS, SqliteIdentity, UsersReadModel};
use muninn_identity::application::{
    Credentials, Hasher, Identity, NewUser, Origin, PortError, Registration, RegistrationMode,
    Sessions, Settings, Tools, Users, Verdict,
};
use muninn_identity::domain::{
    Email, Locale, Password, PasswordHash, Proposal, Registered, SetupToken,
};
use muninn_shared::clock::ManualClock;
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::read_models::ReadModels;
use muninn_shared::store::{Sources, Store, StoreSettings};

pub(super) type Outcome<T> = Result<T, Box<dyn Error + Send + Sync>>;

pub(super) const PASSWORD: &str = "correct horse battery";
pub(super) const DAY: i64 = 24 * 60 * 60 * 1000;

pub(super) fn run<T>(future: impl Future<Output = T>) -> Outcome<T> {
    Ok(tokio::runtime::Runtime::new()?.block_on(future))
}

pub(super) fn sqlite() -> Outcome<SqliteIdentity> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(UuidV7Ids.next_uuid().to_string());
    run(opened(root))?
}

async fn opened(root: PathBuf) -> Outcome<SqliteIdentity> {
    tokio::fs::create_dir_all(&root).await?;
    let settings = StoreSettings::new(root.join("muninn.db"), root.join("master.key"))
        .with_migrations(MIGRATIONS)
        .with_read_models(ReadModels::default().with(UsersReadModel)?);
    let store: Store = Store::open(settings, Sources::default())
        .await?
        .store()
        .clone();
    store.behind_read_models().await?;
    Ok(SqliteIdentity::new(store))
}

pub(super) fn email(text: &str) -> Outcome<Email> {
    Ok(Email::parse(text)?)
}

pub(super) fn hash(text: &str) -> PasswordHash {
    PasswordHash::new(text.to_owned())
}

pub(super) fn new_user(address: &str, stored: &str) -> Outcome<NewUser> {
    let user: UserId = UuidV7Ids.generate();
    let correlation: CorrelationId = UuidV7Ids.generate();
    let context = EventContext::new(user, Instant::from_unix_millis(1), correlation);
    let registered = Registered::new(email(address)?, Locale::PtBr);
    Ok(NewUser::new(registered, hash(stored), context))
}

/// Hashes are the password behind a prefix; `old:` marks a weaker one.
#[derive(Debug, Clone, Default)]
pub(super) struct FakeHasher(pub(super) Arc<AtomicUsize>);

impl Hasher for FakeHasher {
    fn hash(
        &self,
        password: Password,
    ) -> impl Future<Output = Result<PasswordHash, PortError>> + Send {
        ready(Ok(hash(&format!("new:{}", password.expose()))))
    }

    fn verify(
        &self,
        password: Password,
        stored: PasswordHash,
    ) -> impl Future<Output = Result<Verdict, PortError>> + Send {
        self.0.fetch_add(1, Ordering::SeqCst);
        let verdict = match stored.phc().split_once(':') {
            Some(("new", text)) if text == password.expose() => Verdict::Match,
            Some(("old", text)) if text == password.expose() => Verdict::Outdated,
            _ => Verdict::Mismatch,
        };
        ready(Ok(verdict))
    }
}

/// Use cases over a repository, and the handles a test moves.
pub(super) struct World<R> {
    pub(super) identity: Identity<R, FakeHasher>,
    pub(super) clock: ManualClock,
    pub(super) verified: Arc<AtomicUsize>,
}

pub(super) fn world<R: Users + Sessions>(
    repository: R,
    mode: RegistrationMode,
) -> Outcome<World<R>> {
    let clock = ManualClock::new(Instant::from_unix_millis(1_000));
    let hasher = FakeHasher::default();
    let verified = Arc::clone(&hasher.0);
    let tools = Tools::new(
        Arc::new(clock.clone()),
        Arc::new(UuidV7Ids),
        Arc::new(OsSecrets),
    );
    let settings = Settings::new(tools, mode);
    let identity = run(Identity::new(repository, hasher, settings))??;
    Ok(World {
        identity,
        clock,
        verified,
    })
}

pub(super) fn registration(address: &str, token: Option<SetupToken>) -> Outcome<Registration> {
    let origin = Origin::new(UuidV7Ids.generate(), UuidV7Ids.generate());
    let credentials = Credentials::new(email(address)?, Proposal::new(PASSWORD.to_owned()));
    Ok(Registration::new(origin, credentials, Locale::English).with_token(token))
}
