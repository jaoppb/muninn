//! An upgrade from before icons: version 1 openings, a read model that is behind and a rebuild.

use std::path::{Path, PathBuf};

use muninn_accounts::adapters::sqlite::{AccountsReadModel, MIGRATIONS, SqliteAccounts};
use muninn_accounts::application::{Accounts as _, PageQuery};
use muninn_accounts::domain::{
    AccountBank, AccountEvent, BankAccount, BankAccountId, Icon, Institution,
};
use muninn_core::calendar::Instant;
use muninn_core::event_store::{
    Cause, EventContext, EventStream as _, ExpectedVersion, NonEmpty, StreamRef, StreamWrite,
};
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent, StoredEvent};
use muninn_shared::store::migrations::{Migration, SliceMigrations};
use muninn_shared::store::read_models::{ReadModel, ReadModels, Selection};
use muninn_shared::store::{Sources, Store, StoreSettings};
use rusqlite::Transaction;

use super::support::{Outcome, details, ensure, run, user};

/// The read model as it was before icons: only its name and revision matter.
#[derive(Debug, Clone, Copy)]
struct BeforeIcons;

impl ReadModel for BeforeIcons {
    fn name(&self) -> &'static str {
        "accounts.bank_accounts"
    }

    fn revision(&self) -> u32 {
        1
    }

    fn event_types(&self) -> &'static [&'static str] {
        &[]
    }

    fn apply(&self, _: &Transaction<'_>, _: &StoredEvent) -> Result<(), Cause> {
        Ok(())
    }

    fn reset(&self, _: &Transaction<'_>) -> Result<(), Cause> {
        Ok(())
    }
}

/// Writes the opening record of version 1, at this institution.
struct OldOpenings(&'static str);

impl EventCodec<AccountEvent> for OldOpenings {
    fn encode(&self, _: &AccountEvent) -> Result<EncodedEvent, Cause> {
        let json = format!(
            r#"{{"name":"Conta","institution":"{}","opening_balance":{{"minor_units":0,"currency":"BRL"}},"opening_date":"2026-01-01"}}"#,
            self.0
        );
        Ok(EncodedEvent::new(
            "accounts.BankAccountOpened",
            1,
            json.into_bytes(),
        ))
    }

    fn decode(&self, _: RecordedEvent<'_>) -> Result<AccountEvent, Cause> {
        Err("only writes".into())
    }
}

async fn opened(root: &Path, models: ReadModels) -> Outcome<Store> {
    let settings = StoreSettings::new(root.join("muninn.db"), root.join("master.key"))
        .with_migrations(MIGRATIONS)
        .with_read_models(models);
    let opened = Store::open(settings, Sources::default()).await?;
    Ok(opened.store().clone())
}

async fn old_opening(store: &Store, owner: UserId, institution: &'static str) -> Outcome<()> {
    let account_id: BankAccountId = UuidV7Ids.generate();
    let event = AccountEvent::Opened(details("Conta")?);
    let context = EventContext::new(owner, Instant::from_unix_millis(1), UuidV7Ids.generate());
    let write = StreamWrite::new(ExpectedVersion::NoStream, NonEmpty::new(event), context);
    let stream = store.events::<BankAccount, _>(OldOpenings(institution));
    stream
        .append(StreamRef::new(owner, account_id), write)
        .await?;
    Ok(())
}

/// A database from before icons, with an account of each institution.
async fn old_database(root: &Path, owner: UserId) -> Outcome<()> {
    let before = opened(root, ReadModels::default().with(BeforeIcons)?).await?;
    // As at a first start: a database without events records the revision it has.
    ensure!(
        before.behind_read_models().await?.is_empty(),
        "a new database is behind"
    )?;
    old_opening(&before, owner, "Itaú").await?;
    old_opening(&before, owner, "Cooperativa").await
}

/// Each account's icon and bank once the database is rebuilt, newest first.
async fn rebuilt(root: &Path, owner: UserId) -> Outcome<Vec<(Option<Icon>, AccountBank)>> {
    let store = opened(root, ReadModels::default().with(AccountsReadModel)?).await?;
    ensure!(
        !store.behind_read_models().await?.is_empty(),
        "the old read model was not behind"
    )?;
    store.rebuild(&Selection::All).await?;
    let accounts = SqliteAccounts::new(store);
    let found = accounts.list(owner, PageQuery::default()).await?;
    let rows = found.iter().map(|profile| {
        let details = profile.account().details();
        (details.icon(), details.bank().clone())
    });
    Ok(rows.collect())
}

fn typed(text: &str) -> Outcome<AccountBank> {
    Ok(AccountBank::Institution(Institution::parse(text)?))
}

async fn upgraded(root: PathBuf) -> Outcome<()> {
    tokio::fs::create_dir_all(&root).await?;
    let ana = user();
    old_database(&root, ana).await?;
    let rows = rebuilt(&root, ana).await?;
    let expected = [
        (None, typed("Cooperativa")?),
        (Icon::parse("brand-itau").ok(), typed("Itaú")?),
    ];
    ensure!(rows == expected, format!("{rows:?}"))
}

#[test]
fn an_upgrade_rebuilds_the_brand_of_an_accented_institution() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(UuidV7Ids.next_uuid().to_string());
    run(upgraded(root)).unwrap().unwrap();
}

/// The migrations up to the banks.
const BEFORE_BANKS: SliceMigrations = SliceMigrations::new(
    "accounts",
    &[
        Migration::new(
            1,
            include_str!("../../../src/adapters/sqlite/0001_bank_accounts.sql"),
        ),
        Migration::new(
            2,
            include_str!("../../../src/adapters/sqlite/0002_transfers.sql"),
        ),
        Migration::new(
            3,
            include_str!("../../../src/adapters/sqlite/0003_account_icons.sql"),
        ),
    ],
);

/// The rows a database from before banks holds survive the new table.
async fn kept_by_the_bank_migration(root: PathBuf) -> Outcome<()> {
    tokio::fs::create_dir_all(&root).await?;
    let settings = |migrations| {
        StoreSettings::new(root.join("muninn.db"), root.join("master.key"))
            .with_migrations(migrations)
    };
    let before = Store::open(settings(BEFORE_BANKS), Sources::default()).await?;
    let insert = "INSERT INTO accounts_bank_accounts VALUES
                  ('0198c0de-0000-7000-8000-0000000000f1', '0198c0de-0000-7000-8000-0000000000f2',
                   'Conta', 'Inter', 5, 'BRL', '2026-01-01', 0, 1, NULL)";
    let done = before
        .store()
        .call(move |connection| connection.execute(insert, []));
    done.await?;
    drop(before);
    let after = Store::open(settings(MIGRATIONS), Sources::default()).await?;
    let query = "SELECT institution FROM accounts_bank_accounts WHERE bank_id IS NULL";
    let found = after
        .store()
        .call(move |connection| connection.query_row(query, [], |row| row.get::<_, String>(0)));
    ensure!(found.await? == "Inter", "the row is gone")
}

#[test]
fn the_bank_migration_keeps_the_accounts_already_read() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(UuidV7Ids.next_uuid().to_string());
    run(kept_by_the_bank_migration(root)).unwrap().unwrap();
}
