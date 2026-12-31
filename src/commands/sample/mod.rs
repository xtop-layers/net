//! Fresh system samples for quick commands (sinf).

mod interfaces;
mod misc;
mod processes;
mod types;

pub(crate) use interfaces::interfaces;
pub(crate) use misc::{dns, routes};
pub(crate) use processes::processes;
pub(crate) use types::{InterfaceSample, ProcessSample, RouteSample};
