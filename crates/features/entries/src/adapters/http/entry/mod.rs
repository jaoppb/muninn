//! `/expenses`. What does not depend on the kind of entry is in `refusal` and `extract`, for the
//! incomes to reuse (#16).

mod expenses;
mod extract;
mod refusal;
mod wire;

pub(super) use expenses::routes;
