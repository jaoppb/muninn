//! How an entry was paid. The kinds of entry say which methods they take.

use muninn_core::calendar::CalendarDate;

/// A payment method without what it carries, as a list filters by it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MethodKind {
    /// The instant payment system of the Central Bank of Brazil.
    Pix,
    /// A payment slip with a barcode and a due date.
    Boleto,
    /// A debit card.
    Debit,
    /// Notes and coins.
    Cash,
    /// A same-day bank transfer.
    Ted,
    /// The payroll of an employer.
    Payroll,
}

/// How an entry was paid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaymentMethod {
    /// By Pix.
    Pix,
    /// By boleto, with its due date when the person says it.
    Boleto(Option<CalendarDate>),
    /// By debit card.
    Debit,
    /// In cash.
    Cash,
    /// By TED.
    Ted,
    /// Through the payroll of an employer.
    Payroll,
}

impl PaymentMethod {
    /// Which method, without what it carries.
    #[must_use]
    pub const fn kind(self) -> MethodKind {
        match self {
            Self::Pix => MethodKind::Pix,
            Self::Boleto(_) => MethodKind::Boleto,
            Self::Debit => MethodKind::Debit,
            Self::Cash => MethodKind::Cash,
            Self::Ted => MethodKind::Ted,
            Self::Payroll => MethodKind::Payroll,
        }
    }

    /// The due date a boleto carries.
    #[must_use]
    pub const fn due_date(self) -> Option<CalendarDate> {
        match self {
            Self::Boleto(due_date) => due_date,
            Self::Pix | Self::Debit | Self::Cash | Self::Ted | Self::Payroll => None,
        }
    }
}

/// A method the kind of entry does not take.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("this kind of entry is not paid that way")]
pub struct MethodNotAccepted;
