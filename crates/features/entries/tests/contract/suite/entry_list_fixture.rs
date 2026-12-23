//! Entries that differ in everything the list filters by.

use muninn_core::Uuid;
use muninn_core::ids::UserId;
use muninn_entries::application::ListedKind;
use muninn_entries::domain::{AccountId, EntryId, EntryKey, EntryState, PaymentMethod, TagId};

use super::entry_list_support::{Draft, Ledger};
use super::support::{Outcome, user};

/// An entry of the fixture: what the expectation is computed from.
pub(super) struct Spec {
    pub(super) kind: ListedKind,
    pub(super) date: &'static str,
    /// Which of the two accounts.
    pub(super) account: usize,
    pub(super) tags: &'static [usize],
    pub(super) state: EntryState,
    /// Which of the two places or sources.
    pub(super) name: usize,
    pub(super) note: Option<&'static str>,
    pub(super) method: Option<PaymentMethod>,
}

pub(super) const PLACES: [&str; 2] = ["Feira do Zé", "Padaria"];
pub(super) const SOURCES: [&str; 2] = ["Salário  ACME", "Freelance"];

/// An active entry without tags or note, on the account and name of `whose`.
const fn spec(kind: ListedKind, date: &'static str, whose: [usize; 2]) -> Spec {
    Spec {
        kind,
        date,
        account: whose[0],
        tags: &[],
        state: EntryState::Active,
        name: whose[1],
        note: None,
        method: None,
    }
}

const fn tagged(mut entry: Spec, tags: &'static [usize]) -> Spec {
    entry.tags = tags;
    entry
}

const fn noted(mut entry: Spec, note: &'static str) -> Spec {
    entry.note = Some(note);
    entry
}

const fn paid_by(mut entry: Spec, method: PaymentMethod) -> Spec {
    entry.method = Some(method);
    entry
}

const fn voided(mut entry: Spec) -> Spec {
    entry.state = EntryState::Voided;
    entry
}

fn specs() -> [Spec; 8] {
    use ListedKind::{Expense, Income};
    use PaymentMethod::{Boleto, Cash, Debit, Pix, Ted};
    [
        paid_by(tagged(spec(Expense, "2026-01-31", [0, 0]), &[0]), Pix),
        paid_by(
            tagged(spec(Expense, "2026-02-01", [1, 1]), &[1]),
            Boleto(None),
        ),
        paid_by(
            noted(
                tagged(spec(Expense, "2026-02-15", [0, 1]), &[0, 1]),
                "Pão  de\nqueijo",
            ),
            Debit,
        ),
        paid_by(voided(spec(Expense, "2026-02-28", [0, 0])), Pix),
        paid_by(tagged(spec(Income, "2026-02-01", [0, 0]), &[0]), Ted),
        noted(
            tagged(spec(Income, "2026-02-15", [1, 1]), &[1]),
            "Café com pão",
        ),
        paid_by(voided(spec(Income, "2026-03-01", [1, 0])), Cash),
        tagged(spec(Expense, "2026-03-01", [1, 0]), &[0]),
    ]
}

/// The ids of the fixture's accounts and tags, and what was registered.
pub(super) struct Fixture {
    pub(super) owner: UserId,
    pub(super) accounts: [AccountId; 2],
    pub(super) tags: [TagId; 2],
    pub(super) made: Vec<(EntryId, Spec)>,
}

/// The places and then the sources.
async fn names<L: Ledger>(ledger: &L, draft: &Draft) -> Outcome<[[Uuid; 2]; 2]> {
    let mut earned = draft.clone();
    earned.kind = ListedKind::Income;
    Ok([
        [
            ledger.named(draft, PLACES[0]).await?,
            ledger.named(draft, PLACES[1]).await?,
        ],
        [
            ledger.named(&earned, SOURCES[0]).await?,
            ledger.named(&earned, SOURCES[1]).await?,
        ],
    ])
}

/// What `entry` of the fixture says, given what it points at.
fn draft(fixture: &Fixture, names: [[Uuid; 2]; 2], entry: &Spec) -> Draft {
    let account = fixture.accounts[entry.account];
    let mut draft = Draft::new(fixture.owner, account, entry.date);
    draft.kind = entry.kind;
    draft.counterparty = names[usize::from(entry.kind == ListedKind::Income)][entry.name];
    draft.tags = entry.tags.iter().map(|tag| fixture.tags[*tag]).collect();
    draft.note = entry.note;
    draft.method = entry.method;
    draft
}

async fn recorded<L: Ledger>(ledger: &L, draft: &Draft, state: EntryState) -> Outcome<()> {
    ledger.add(draft).await?;
    if state == EntryState::Voided {
        let key = EntryKey::new(draft.owner, draft.entry_id);
        ledger.void(draft.kind, key).await?;
    }
    Ok(())
}

async fn empty<L: Ledger>(ledger: &L) -> Outcome<Fixture> {
    let owner = user();
    Ok(Fixture {
        owner,
        accounts: [ledger.account(owner), ledger.account(owner)],
        tags: [ledger.tag(owner).await?, ledger.tag(owner).await?],
        made: Vec::new(),
    })
}

pub(super) async fn fixture<L: Ledger>(ledger: &L) -> Outcome<Fixture> {
    let mut fixture = empty(ledger).await?;
    let any = Draft::new(fixture.owner, fixture.accounts[0], "2026-01-01");
    let names = names(ledger, &any).await?;
    for entry in specs() {
        let draft = draft(&fixture, names, &entry);
        recorded(ledger, &draft, entry.state).await?;
        fixture.made.push((draft.entry_id, entry));
    }
    Ok(fixture)
}
