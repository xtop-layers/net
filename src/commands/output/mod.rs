//! Command output rendering (text and JSON).

mod interfaces;
mod misc;
mod processes;
mod table;

pub(crate) use interfaces::{interfaces, summary};
pub(crate) use misc::{dns, routes};
pub(crate) use processes::processes;
