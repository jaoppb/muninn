//! The uniform error body: a stable `code` plus parameters, never prose.

use std::collections::BTreeMap;

use axum::Json;
use axum::http::header::RETRY_AFTER;
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use utoipa::ToSchema;

/// The machine-readable reason of a failed request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    /// No route matches the path.
    NotFound,
    /// The path exists but not for this method.
    MethodNotAllowed,
    /// The server failed.
    InternalError,
    /// The server cannot do its work right now.
    Unavailable,
    /// The request cannot be read.
    InvalidRequest,
    /// The email and password do not match a user.
    InvalidCredentials,
    /// There is no live session.
    Unauthenticated,
    /// Registration is closed.
    RegistrationClosed,
    /// The first registration needs the setup token.
    InvalidSetupToken,
    /// Another user has this email.
    EmailTaken,
    /// A record with this id exists.
    AlreadyExists,
    /// The email is not an address.
    InvalidEmail,
    /// The password is shorter than 12 characters.
    PasswordTooShort,
    /// The password is longer than 128 characters.
    PasswordTooLong,
    /// The password is the email.
    PasswordIsEmail,
    /// The request did not come from the app's own origin.
    OriginRefused,
    /// The `X-CSRF-Token` header is missing or is not the session's.
    InvalidCsrfToken,
    /// A state-changing request must be `application/json`.
    UnsupportedMediaType,
    /// Too many attempts; `Retry-After` says when to try again.
    TooManyRequests,
    /// The body is larger than the server reads.
    PayloadTooLarge,
    /// The record is no longer at the `version` the request saw.
    VersionConflict,
    /// The record is no longer at the version of `If-Match`.
    PreconditionFailed,
    /// An action must say which version it saw.
    PreconditionRequired,
    /// The name is empty, too long or holds a control character.
    InvalidName,
    /// Another record of the person has this name.
    NameTaken,
    /// The tag is archived already.
    TagAlreadyArchived,
    /// The tag is not archived.
    TagNotArchived,
    /// The bank account is archived and takes no change.
    AccountArchived,
    /// The credit card is archived and takes no change.
    CardArchived,
    /// Not a day of the month from 1 to 31.
    InvalidDay,
    /// Not an ISO 4217 currency code.
    UnknownCurrency,
    /// The amount is not in the currency of the record.
    CurrencyMismatch,
    /// The place is archived already.
    PlaceAlreadyArchived,
    /// The place is not archived.
    PlaceNotArchived,
    /// The source is archived already.
    SourceAlreadyArchived,
    /// The source is not archived.
    SourceNotArchived,
    /// The person has no bank account with this id.
    UnknownAccount,
    /// The person has no credit card with this id.
    UnknownCard,
    /// The card statement is closed, so nothing that moves money changes on it.
    StatementClosed,
    /// The person has no place with this id.
    UnknownPlace,
    /// The person has no source with this id.
    UnknownSource,
    /// The person has no tag with this id.
    UnknownTag,
    /// The place is archived, so no entry can start using it.
    PlaceArchived,
    /// The source is archived, so no entry can start using it.
    SourceArchived,
    /// The tag is archived, so no entry can start using it.
    TagArchived,
    /// The entry is voided and takes no change.
    EntryVoided,
    /// The value of an entry is above zero.
    InvalidAmount,
    /// The note is too long or holds a control character.
    InvalidNote,
    /// An entry has at most 20 tags.
    TooManyTags,
    /// The kind of entry is not paid that way.
    MethodNotAccepted,
    /// A transfer needs two different accounts.
    SameAccount,
    /// The transfer is voided and takes no change.
    TransferVoided,
    /// Not a key of the icon catalogue.
    UnknownIcon,
    /// Not a key of the color palette.
    UnknownColor,
    /// The bank is archived already.
    BankAlreadyArchived,
    /// The bank is not archived.
    BankNotArchived,
    /// The statement has not closed, so it cannot be paid.
    StatementOpen,
    /// A statement payment is not dated before the closing date.
    PaymentBeforeClosing,
    /// A statement payment is at most what is outstanding.
    PaymentExceedsOutstanding,
    /// The carried amount is at least what the payment leaves.
    CarryBelowRemainder,
    /// The statement payment is voided already.
    PaymentVoided,
    /// The next statement, which holds the carried amount, has a payment.
    NextStatementPaid,
    /// A statement is not due before it closes.
    DueDateBeforeClosing,
    /// The person has no bank with this id.
    UnknownBank,
    /// The bank is archived, so no account or card can start using it.
    ArchivedBank,
    /// The card's bank offers no such product.
    UnknownCardProduct,
    /// The last digits of a card are exactly 4 digits.
    InvalidLastFour,
    /// The person has no expense with this id.
    UnknownExpense,
    /// The expense is voided, so nothing of it can be refunded.
    ExpenseVoided,
    /// Only a card purchase can be refunded.
    NotACardPurchase,
    /// The change would leave a refund of the expense without what it refunds.
    ExpenseRefunded,
    /// A refund is not dated before its purchase.
    RefundBeforePurchase,
    /// The refunds of a purchase come to at most what was bought.
    RefundExceedsPurchase,
    /// The refund is voided and takes no change.
    RefundVoided,
}

impl ErrorCode {
    const fn status(self) -> StatusCode {
        match self {
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
            Self::InternalError => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
            Self::InvalidRequest => StatusCode::BAD_REQUEST,
            Self::InvalidCredentials | Self::Unauthenticated => StatusCode::UNAUTHORIZED,
            Self::RegistrationClosed
            | Self::InvalidSetupToken
            | Self::OriginRefused
            | Self::InvalidCsrfToken => StatusCode::FORBIDDEN,
            Self::UnsupportedMediaType => StatusCode::UNSUPPORTED_MEDIA_TYPE,
            Self::TooManyRequests => StatusCode::TOO_MANY_REQUESTS,
            Self::PayloadTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            Self::PreconditionFailed => StatusCode::PRECONDITION_FAILED,
            Self::PreconditionRequired => StatusCode::PRECONDITION_REQUIRED,
            Self::EntryVoided
            | Self::TransferVoided
            | Self::PaymentVoided
            | Self::RefundVoided
            | Self::NextStatementPaid => StatusCode::CONFLICT,
            other => other.refused_record_status(),
        }
    }

    /// A conflict with what is stored, or else a rule of the domain.
    const fn refused_record_status(self) -> StatusCode {
        use ErrorCode::{AlreadyExists, EmailTaken, NameTaken, VersionConflict};
        match self {
            EmailTaken | AlreadyExists | VersionConflict | NameTaken => StatusCode::CONFLICT,
            _ => StatusCode::UNPROCESSABLE_ENTITY,
        }
    }

    /// This code, naming the request field at fault.
    #[must_use]
    pub fn naming(self, field: &str) -> Failure {
        let mut failure = Failure::from(self);
        failure.params.insert("field", field.to_owned());
        failure
    }

    /// This code, telling the client to wait `seconds` before trying again.
    #[must_use]
    pub fn retry_after(self, seconds: u64) -> Failure {
        let mut failure = Failure::from(self);
        failure.wait = Some(seconds);
        failure
    }
}

/// The body of every failed request.
#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorBody {
    /// Why the request failed.
    code: ErrorCode,
    /// Values the client needs to explain the failure, such as the field at fault.
    params: BTreeMap<&'static str, String>,
    /// Sent as `Retry-After`.
    #[serde(skip)]
    wait: Option<u64>,
}

/// A refused request, ready to be answered.
pub type Failure = ErrorBody;

impl From<ErrorCode> for ErrorBody {
    fn from(code: ErrorCode) -> Self {
        Self {
            code,
            params: BTreeMap::new(),
            wait: None,
        }
    }
}

impl IntoResponse for ErrorBody {
    fn into_response(self) -> Response {
        let wait = self.wait;
        let mut response = (self.code.status(), Json(self)).into_response();
        let retry = wait.map(|seconds| (RETRY_AFTER, HeaderValue::from(seconds)));
        response.headers_mut().extend(retry);
        response
    }
}

impl IntoResponse for ErrorCode {
    fn into_response(self) -> Response {
        ErrorBody::from(self).into_response()
    }
}
