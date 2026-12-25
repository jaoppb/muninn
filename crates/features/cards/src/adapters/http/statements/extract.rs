//! The statement a path names.

use axum::extract::rejection::PathRejection;
use axum::extract::{FromRequestParts, Path};
use axum::http::HeaderMap;
use axum::http::request::Parts;
use muninn_core::Uuid;
use muninn_core::calendar::CalendarDate;
use muninn_shared::http::{Actor, ErrorCode, Failure, Precondition};
use serde::Deserialize;

use crate::adapters::http::extract::{Caller, key};
use crate::adapters::http::wire::card_id;
use crate::application::{Edit, Request, StatementTarget};
use crate::domain::{CardKey, CreditCardId, PaymentId};

#[derive(Deserialize)]
pub(super) struct StatementPath {
    #[serde(rename = "id")]
    card: String,
    closing: String,
}

impl StatementPath {
    fn named(self) -> Option<NamedStatement> {
        Some(NamedStatement {
            card_id: card_id(&self.card)?,
            closing: self.closing.parse().ok()?,
        })
    }

    /// Neither a card without a UUID v7 nor a text that is no date names a statement.
    pub(super) fn parsed(
        path: Result<Path<Self>, PathRejection>,
    ) -> Result<NamedStatement, Failure> {
        let found = path.ok().and_then(|Path(path)| path.named());
        found.ok_or_else(|| ErrorCode::NotFound.into())
    }
}

pub(super) struct NamedStatement {
    card_id: CreditCardId,
    closing: CalendarDate,
}

impl NamedStatement {
    pub(super) const fn card_id(&self) -> CreditCardId {
        self.card_id
    }

    pub(super) const fn closing(&self) -> CalendarDate {
        self.closing
    }
}

#[derive(Deserialize)]
pub(super) struct PaymentSegment {
    #[serde(rename = "paymentId")]
    payment: String,
}

impl PaymentSegment {
    /// No payment has an id that is not a UUID v7.
    pub(super) fn parsed(path: Result<Path<Self>, PathRejection>) -> Result<PaymentId, Failure> {
        let found = path.ok().and_then(|Path(path)| id_of(&path.payment));
        found.ok_or_else(|| ErrorCode::NotFound.into())
    }
}

fn id_of(text: &str) -> Option<PaymentId> {
    let parsed = Uuid::parse_str(text).ok();
    let parsed = parsed.filter(|uuid| uuid.get_version_num() == 7);
    parsed.map(PaymentId::from)
}

/// One payment of a statement, as the actor sees its card.
pub(super) struct NamedPayment {
    card: CardKey,
    closing: CalendarDate,
    payment_id: PaymentId,
}

impl NamedPayment {
    pub(super) const fn card(&self) -> CardKey {
        self.card
    }

    pub(super) const fn closing(&self) -> CalendarDate {
        self.closing
    }

    pub(super) const fn payment_id(&self) -> PaymentId {
        self.payment_id
    }
}

impl<S: Send + Sync> FromRequestParts<S> for NamedPayment {
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Failure> {
        let actor = Actor::from_request_parts(parts, state).await?;
        let path = Path::<StatementPath>::from_request_parts(parts, state).await;
        let named = StatementPath::parsed(path)?;
        let payment = Path::<PaymentSegment>::from_request_parts(parts, state).await;
        Ok(Self {
            card: CardKey::new(actor.user(), named.card_id),
            closing: named.closing,
            payment_id: PaymentSegment::parsed(payment)?,
        })
    }
}

/// The statement an action is on, and the headers that state the version it saw.
pub(super) struct Acting {
    request: Request,
    closing: CalendarDate,
    headers: HeaderMap,
}

impl Acting {
    pub(super) const fn closing(&self) -> CalendarDate {
        self.closing
    }

    pub(super) const fn card_id(&self) -> CreditCardId {
        self.request.key().card_id()
    }

    /// The target of an action that saw the version in `If-Match`.
    pub(super) fn target(&self) -> Result<Seen, Failure> {
        let precondition = Precondition::required(&self.headers)?;
        let edit = Edit::new(self.request, precondition.version());
        Ok(Seen {
            target: StatementTarget::new(edit, self.closing),
            precondition,
        })
    }
}

pub(super) struct Seen {
    target: StatementTarget,
    precondition: Precondition,
}

impl Seen {
    pub(super) const fn target(&self) -> StatementTarget {
        self.target
    }

    pub(super) const fn precondition(&self) -> Precondition {
        self.precondition
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Acting {
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Failure> {
        let caller = Caller::from_request_parts(parts, state).await?;
        let path = Path::<StatementPath>::from_request_parts(parts, state).await;
        let named = StatementPath::parsed(path)?;
        Ok(Self {
            request: caller.about(named.card_id),
            closing: named.closing,
            headers: parts.headers.clone(),
        })
    }
}

/// The card a list of statements is of, as the actor sees it.
pub(super) struct Listed(CardKey);

impl Listed {
    pub(super) const fn key(&self) -> CardKey {
        self.0
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Listed {
    type Rejection = Failure;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Failure> {
        let actor = Actor::from_request_parts(parts, state).await?;
        let path = Path::<String>::from_request_parts(parts, state).await;
        key(actor, path).map(Self)
    }
}
