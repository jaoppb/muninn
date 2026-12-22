//! The read models `crates/server` hands to the store.

use std::fmt;
use std::sync::Arc;

use super::{ReadModel, ReadModelError, Selection};

/// Two read models cannot share a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the read model `{0}` is registered twice")]
pub struct DuplicateName(&'static str);

/// Every read model of the server, in the order they apply. Clones share them.
#[derive(Clone, Default)]
pub struct ReadModels(Vec<Arc<dyn ReadModel>>);

impl fmt::Debug for ReadModels {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_list().entries(self.names()).finish()
    }
}

impl ReadModels {
    /// These read models and `model`.
    ///
    /// # Errors
    ///
    /// When its name is taken.
    pub fn with(mut self, model: impl ReadModel) -> Result<Self, DuplicateName> {
        let name = model.name();
        let free = self.names().all(|taken| taken != name);
        free.then_some(()).ok_or(DuplicateName(name))?;
        self.0.push(Arc::new(model));
        Ok(self)
    }

    /// Their names.
    pub fn names(&self) -> impl Iterator<Item = &'static str> {
        self.0.iter().map(|model| model.name())
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = &dyn ReadModel> {
        self.0.iter().map(AsRef::as_ref)
    }

    pub(super) fn select(&self, selection: &Selection) -> Result<Self, ReadModelError> {
        match selection {
            Selection::All => Ok(self.clone()),
            Selection::Named(name) => self.only(name),
        }
    }

    fn only(&self, name: &str) -> Result<Self, ReadModelError> {
        let found = self.0.iter().find(|model| model.name() == name);
        let unknown = || ReadModelError::Unknown {
            name: name.to_owned(),
            registered: self.names().collect::<Vec<_>>().join(", "),
        };
        found
            .map(|model| Self(vec![Arc::clone(model)]))
            .ok_or_else(unknown)
    }
}
