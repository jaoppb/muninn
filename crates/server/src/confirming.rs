//! What `recurrences` and `entries` ask of each other: confirming an occurrence registers an
//! entry, and voiding that entry returns the occurrence to pending, each in one transaction.

use std::error::Error;
use std::sync::{Arc, OnceLock};

use muninn_core::Uuid;
use muninn_core::event_store::Part;
use muninn_entries::adapters::http::{
    ExpenseService, IncomeService, expense_refusal, income_refusal,
};
use muninn_entries::application::{
    EntryRefusal, EntryRequest, PortError as EntriesPortError, Tied, Ties, Together, WriteError,
};
use muninn_entries::domain::{
    Amount, CounterpartyId, Description, EntryDetails, EntryKey, EntryKind, ExpenseKind,
    IncomeKind, PaidFrom, PaymentMethod, Posting, TagSet,
};
use muninn_recurrences::adapters::http::{EntryRefused, RecurrenceService};
use muninn_recurrences::application::{
    Busy, ConfirmError, Entries as ConfirmedEntries, EntryDraft, PortError, RecurrenceRefusal,
    VoidedEntry,
};
use muninn_recurrences::domain::{Method, Payment, Spending};
use muninn_shared::http::Failure;

use crate::entries::Entries;

/// The recurrences, known once they are built: the entries they ask are built first.
#[derive(Debug, Clone, Default)]
pub(crate) struct LateRecurrences(Arc<OnceLock<Arc<RecurrenceService>>>);

/// The recurrences were asked before the server finished building them.
#[derive(Debug, Clone, Copy, thiserror::Error)]
#[error("the recurrences are not built yet")]
struct Unbuilt;

impl LateRecurrences {
    /// From now on, `book` answers.
    pub(crate) fn bind(&self, book: Arc<RecurrenceService>) {
        self.0.get_or_init(|| book);
    }
}

impl Ties for LateRecurrences {
    async fn voiding(&self, request: EntryRequest) -> Result<Option<Part>, EntriesPortError> {
        let unbuilt = || EntriesPortError::Failed(Unbuilt.into());
        let book = self.0.get().ok_or_else(unbuilt)?;
        let key = request.key();
        let entry = Uuid::from(key.entry_id()).into();
        let voided = VoidedEntry::new(key.owner(), entry, request.correlation());
        book.entry_voided(voided).await.map_err(unvoided)
    }
}

fn unvoided(refusal: RecurrenceRefusal) -> EntriesPortError {
    match refusal {
        RecurrenceRefusal::Port(PortError::Busy(cause)) => EntriesPortError::Busy(cause),
        other => EntriesPortError::Failed(other.into()),
    }
}

/// The entries, as confirming an occurrence registers one.
#[derive(Debug, Clone)]
pub(crate) struct EntryConfirming {
    expenses: Arc<ExpenseService>,
    incomes: Arc<IncomeService>,
}

impl EntryConfirming {
    /// Over the books of `entries`.
    pub(crate) fn new(entries: &Entries) -> Self {
        Self {
            expenses: entries.expenses(),
            incomes: entries.incomes(),
        }
    }

    async fn spend(
        &self,
        request: EntryRequest,
        tied: Tied<ExpenseKind>,
    ) -> Result<(), ConfirmError> {
        let registered = self.expenses.register_tied(request, tied).await;
        registered
            .map(drop)
            .map_err(|error| refused(error, expense_refusal))
    }

    async fn receive(
        &self,
        request: EntryRequest,
        tied: Tied<IncomeKind>,
    ) -> Result<(), ConfirmError> {
        let registered = self.incomes.register_tied(request, tied).await;
        registered
            .map(drop)
            .map_err(|error| refused(error, income_refusal))
    }
}

impl ConfirmedEntries for EntryConfirming {
    async fn register(&self, draft: EntryDraft, occurrence: Part) -> Result<(), ConfirmError> {
        let asked = draft.request();
        let entry = Uuid::from(draft.entry()).into();
        let key = EntryKey::new(asked.key().owner(), entry);
        let request = EntryRequest::new(key, asked.correlation());
        let with = Together::default().and(Some(occurrence));
        match details(&draft)? {
            Details::Expense(found) => self.spend(request, Tied::new(found, with)).await,
            Details::Income(found) => self.receive(request, Tied::new(found, with)).await,
        }
    }
}

/// The entry an occurrence registers, of one kind or the other.
#[derive(Debug)]
enum Details {
    Expense(EntryDetails<ExpenseKind>),
    Income(EntryDetails<IncomeKind>),
}

fn details(draft: &EntryDraft) -> Result<Details, ConfirmError> {
    match draft.terms().payment() {
        Payment::Spent { place, spending } => {
            expense(draft, Uuid::from(place).into(), spending).map(Details::Expense)
        }
        Payment::Received {
            source,
            into,
            method,
        } => {
            let paid = Paid::new(PaidFrom::Account(Uuid::from(into).into()), method);
            detailed(draft, Uuid::from(source).into(), paid).map(Details::Income)
        }
    }
}

/// From what an entry is paid, and how when it says.
#[derive(Debug, Clone, Copy)]
struct Paid {
    from: PaidFrom,
    method: Option<PaymentMethod>,
}

impl Paid {
    fn new(from: PaidFrom, method: Option<Method>) -> Self {
        Self {
            from,
            method: method.map(entry_method),
        }
    }
}

const fn entry_method(method: Method) -> PaymentMethod {
    match method {
        Method::Pix => PaymentMethod::Pix,
        Method::Boleto => PaymentMethod::Boleto(None),
        Method::Debit => PaymentMethod::Debit,
        Method::Cash => PaymentMethod::Cash,
        Method::Ted => PaymentMethod::Ted,
        Method::Payroll => PaymentMethod::Payroll,
    }
}

fn expense(
    draft: &EntryDraft,
    place: CounterpartyId<ExpenseKind>,
    spending: Spending,
) -> Result<EntryDetails<ExpenseKind>, ConfirmError> {
    let paid = match spending {
        Spending::Account { account, method } => {
            Paid::new(PaidFrom::Account(Uuid::from(account).into()), Some(method))
        }
        Spending::Card(card) => Paid::new(PaidFrom::CreditCard(Uuid::from(card).into()), None),
    };
    detailed(draft, place, paid)
}

/// The entry of `draft` with `counterparty`, paid as `paid`.
fn detailed<K: EntryKind>(
    draft: &EntryDraft,
    counterparty: CounterpartyId<K>,
    paid: Paid,
) -> Result<EntryDetails<K>, ConfirmError> {
    let terms = draft.terms();
    let amount = Amount::new(terms.value().money()).map_err(unfit)?;
    let tags = terms.tags().iter().map(|tag| Uuid::from(tag).into());
    let described = Description::new(counterparty)
        .noted(terms.note().cloned())
        .tagged(TagSet::new(tags).map_err(unfit)?)
        .paid_with(paid.method)
        .map_err(unfit)?;
    let posting = Posting::new(amount, draft.date(), paid.from);
    Ok(EntryDetails::new(posting, described))
}

/// Terms a recurrence keeps and an entry does not take: a fault of the server, not of the person.
fn unfit(error: impl Error + Send + Sync + 'static) -> ConfirmError {
    PortError::Failed(Box::new(error)).into()
}

fn refused(error: EntryRefusal, answer: fn(&EntryRefusal) -> Failure) -> ConfirmError {
    match error {
        EntryRefusal::Write(WriteError::IdTaken) => ConfirmError::IdTaken,
        EntryRefusal::Write(WriteError::Stale | WriteError::Moved) => ConfirmError::Stale,
        EntryRefusal::Write(WriteError::Port(error)) | EntryRefusal::Port(error) => {
            from_entries(error).into()
        }
        other => ConfirmError::Refused(Box::new(EntryRefused::new(answer(&other)))),
    }
}

fn from_entries(error: EntriesPortError) -> PortError {
    match error {
        EntriesPortError::Busy(_) => PortError::Busy(Busy.into()),
        EntriesPortError::Failed(cause) => PortError::Failed(cause),
    }
}
