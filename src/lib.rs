//! Net layer library: continuous network scene renderer and quick commands.

#![forbid(unsafe_code)]

mod actions;
mod app;
mod commands;
mod description;
mod extra;
mod render;

pub use app::{handle, NetLayer};

#[cfg(test)]
mod tests;
