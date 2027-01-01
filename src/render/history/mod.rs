//! Rate history and per-tick packet/error rate calculation.

mod counters;
mod finish;
mod lifecycle;
mod read;
mod types;
mod update;

pub(crate) use types::History;
