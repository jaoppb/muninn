//! `reports.months`: every table of the slice, from the events of accounts, tags and entries.

use muninn_accounts::events::{AccountCodec, BankAccount, Transfer, TransferCodec};
use muninn_banks::events::{Bank, BankCodec};
use muninn_cards::events::{CardCodec, CreditCard, Ledger, LedgerCodec};
use muninn_core::event_store::{Aggregate, Cause};
use muninn_entries::events::{
    Entry, ExpenseCodec, ExpenseKind, INTEREST_TAG_CHOSEN, IncomeCodec, IncomeKind, InterestChoice,
    InterestCodec, Item, RefundCodec, Refunds, TagCodec, TagKind,
};
use muninn_shared::store::events::{EventCodec, RecordedEvent, StoredEvent, StoredPayload};
use muninn_shared::store::read_models::ReadModel;
use rusqlite::Transaction;

use super::dated::Dated;
use super::{accounts, banks, cards, entries, interest, payments, tags, transfers};
use crate::adapters::changes::{entry_change, refund_change};

/// The types of every event a month is made of.
const TYPES: [&str; 40] = {
    let [opened, renamed, corrected, archived, redrawn, tinted] =
        muninn_accounts::events::EVENT_TYPES;
    let [moved, remade, unmoved] = muninn_accounts::events::TRANSFER_TYPES;
    let [spent, respent, unspent] = muninn_entries::events::EXPENSE_TYPES;
    let [returned, reworked, withdrawn] = muninn_entries::events::REFUND_TYPES;
    let [earned, reearned, unearned] = muninn_entries::events::INCOME_TYPES;
    let [created, retitled, shelved, unshelved, retagged, recolored] =
        muninn_entries::events::TAG_TYPES;
    let [paid, unpaid, redated] = muninn_cards::events::LEDGER_EVENT_TYPES;
    let [issued, edited, shut, reissued, repainted, reruled] = muninn_cards::events::EVENT_TYPES;
    let [founded, rebranded, closed, reopened, restamped, redyed] =
        muninn_banks::events::EVENT_TYPES;
    [
        opened,
        renamed,
        corrected,
        archived,
        spent,
        respent,
        unspent,
        earned,
        reearned,
        unearned,
        created,
        retitled,
        shelved,
        unshelved,
        moved,
        remade,
        unmoved,
        redrawn,
        retagged,
        paid,
        unpaid,
        redated,
        issued,
        edited,
        shut,
        reissued,
        INTEREST_TAG_CHOSEN,
        founded,
        rebranded,
        closed,
        reopened,
        restamped,
        tinted,
        recolored,
        repainted,
        redyed,
        reruled,
        returned,
        reworked,
        withdrawn,
    ]
};

const TABLES: [&str; 16] = [
    "reports_accounts",
    "reports_tags",
    "reports_entries",
    "reports_entry_tags",
    "reports_account_totals",
    "reports_tag_totals",
    "reports_overlaps",
    "reports_transfers",
    "reports_card_totals",
    "reports_card_payments",
    "reports_card_cycles",
    "reports_card_due_dates",
    "reports_cards",
    "reports_banks",
    "reports_interest_tags",
    "reports_refunds",
];

/// The read model of the months.
#[derive(Debug, Clone, Copy, Default)]
pub struct MonthsReadModel;

fn decoded<E>(codec: &impl EventCodec<E>, event: &StoredEvent) -> Result<E, Cause> {
    let kind = event.envelope().kind();
    let StoredPayload::Json(json) = event.payload() else {
        return Err("the record is gone".into());
    };
    let record = RecordedEvent::new(kind.event_type(), kind.schema_version(), json);
    codec.decode(record)
}

fn dated<E>(codec: &impl EventCodec<E>, event: &StoredEvent) -> Result<Dated<E>, Cause> {
    let happened = event.envelope().context().occurred_at();
    Ok(Dated::new(happened, decoded(codec, event)?))
}

/// Applies an event of an entry, of either kind.
fn entry(transaction: &Transaction<'_>, event: &StoredEvent) -> Result<(), Cause> {
    let stream = event.envelope().stream();
    let change = if stream.stream_type() == Entry::<ExpenseKind>::STREAM_TYPE {
        entry_change(&decoded(&ExpenseCodec, event)?)
    } else {
        entry_change(&decoded(&IncomeCodec, event)?)
    };
    entries::apply(transaction, stream, change)
}

fn applied(transaction: &Transaction<'_>, event: &StoredEvent) -> Result<(), Cause> {
    let stream = event.envelope().stream();
    match stream.stream_type() {
        BankAccount::STREAM_TYPE => {
            accounts::apply(transaction, stream, &dated(&AccountCodec, event)?)
        }
        Transfer::STREAM_TYPE => {
            transfers::apply(transaction, stream, &decoded(&TransferCodec, event)?)
        }
        Bank::STREAM_TYPE => banks::apply(transaction, stream, &dated(&BankCodec, event)?),
        Ledger::STREAM_TYPE => payments::apply(transaction, stream, &decoded(&LedgerCodec, event)?),
        CreditCard::STREAM_TYPE => cards::apply(transaction, stream, &dated(&CardCodec, event)?),
        InterestChoice::STREAM_TYPE => {
            interest::apply(transaction, stream, decoded(&InterestCodec, event)?)
        }
        Item::<TagKind>::STREAM_TYPE => tags::apply(transaction, stream, &dated(&TagCodec, event)?),
        Entry::<ExpenseKind>::STREAM_TYPE | Entry::<IncomeKind>::STREAM_TYPE => {
            entry(transaction, event)
        }
        Refunds::STREAM_TYPE => {
            let change = refund_change(&decoded(&RefundCodec, event)?);
            entries::refund(transaction, stream, change)
        }
        _ => Err("not a stream of a month".into()),
    }
}

impl ReadModel for MonthsReadModel {
    fn name(&self) -> &'static str {
        "reports.months"
    }

    fn revision(&self) -> u32 {
        11
    }

    fn event_types(&self) -> &'static [&'static str] {
        &TYPES
    }

    fn apply(&self, transaction: &Transaction<'_>, event: &StoredEvent) -> Result<(), Cause> {
        applied(transaction, event)
    }

    fn reset(&self, transaction: &Transaction<'_>) -> Result<(), Cause> {
        let mut emptied = TABLES.iter().map(|table| format!("DELETE FROM {table};"));
        let script: String = emptied.by_ref().collect();
        transaction.execute_batch(&script)?;
        Ok(())
    }
}
