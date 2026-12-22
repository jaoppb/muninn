//! A list with at least one item.

/// One or more items, in order: a stream exists only with events, and an append never writes
/// nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonEmpty<T>(Vec<T>);

impl<T> NonEmpty<T> {
    /// A list of one item. [`Extend::extend`] adds more.
    #[must_use]
    pub fn new(head: T) -> Self {
        Self(vec![head])
    }

    /// The items in order.
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.0.iter()
    }
}

impl<T> Extend<T> for NonEmpty<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, items: I) {
        self.0.extend(items);
    }
}

impl<T> IntoIterator for NonEmpty<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'items, T> IntoIterator for &'items NonEmpty<T> {
    type Item = &'items T;
    type IntoIter = std::slice::Iter<'items, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
