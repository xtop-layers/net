//! Layer-local warning collection from snapshot data and tick history.

mod checks;
mod rates;
mod wireless;

pub(crate) use checks::collect;
pub(crate) use wireless::weak_wifi;
