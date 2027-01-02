//! Reading the unions of a request. A field of another `type` than the one sent is refused by
//! name (ADR 0018), which serde cannot say.

use muninn_shared::http::{ErrorCode, Failure};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

/// The fields one `type` takes.
struct Variant {
    tag: &'static str,
    fields: &'static [&'static str],
}

/// A union found at `path` in a body.
pub(super) struct Union {
    path: &'static str,
    variants: &'static [Variant],
}

pub(super) const TERMS: Union = Union {
    path: "terms",
    variants: &[
        Variant {
            tag: "expense",
            fields: &["value", "placeId", "paidFrom", "note", "tagIds"],
        },
        Variant {
            tag: "income",
            fields: &["value", "accountId", "sourceId", "method", "note", "tagIds"],
        },
    ],
};

pub(super) const PAID_FROM: Union = Union {
    path: "terms.paidFrom",
    variants: &[
        Variant {
            tag: "account",
            fields: &["accountId", "method"],
        },
        Variant {
            tag: "credit_card",
            fields: &["cardId"],
        },
    ],
};

pub(super) const RULE: Union = Union {
    path: "rule",
    variants: &[
        Variant {
            tag: "week",
            fields: &["every", "weekday"],
        },
        Variant {
            tag: "month",
            fields: &["every", "day"],
        },
    ],
};

pub(super) const LIMIT: Union = Union {
    path: "limit",
    variants: &[
        Variant {
            tag: "until",
            fields: &["until"],
        },
        Variant {
            tag: "times",
            fields: &["times"],
        },
    ],
};

impl Union {
    /// The object at the path, when `root` is what its first name holds.
    fn found<'a>(&self, root: &'a Value) -> Option<&'a Map<String, Value>> {
        let below = self.path.split('.').skip(1);
        let mut names = below;
        names
            .try_fold(root, |value, name| value.get(name))?
            .as_object()
    }

    fn takes(&self, name: &str) -> bool {
        let mut variants = self.variants.iter();
        variants.any(|variant| variant.fields.contains(&name))
    }

    /// The first field sent that only another `type` takes.
    fn stray<'a>(&self, sent: &'a Map<String, Value>) -> Option<&'a str> {
        let tag = sent.get("type")?.as_str()?;
        let chosen = self.variants.iter().find(|variant| variant.tag == tag)?;
        let mut names = sent.keys().map(String::as_str);
        names.find(|name| !chosen.fields.contains(name) && self.takes(name))
    }

    /// Refuses a field of another `type`, reading from the value of the path's first name.
    pub(super) fn accepts(&self, root: &Value) -> Result<(), Failure> {
        let stray = self.found(root).and_then(|sent| self.stray(sent));
        stray.map_or(Ok(()), |name| Err(self.refusal(name)))
    }

    fn refusal(&self, name: &str) -> Failure {
        let field = format!("{}.{name}", self.path);
        ErrorCode::FieldNotAccepted.naming(&field)
    }

    /// The union sent as `root`.
    pub(super) fn read<T: DeserializeOwned>(&self, root: &Value) -> Result<T, Failure> {
        self.accepts(root)?;
        T::deserialize(root).map_err(|_| ErrorCode::InvalidRequest.naming(self.path))
    }
}
