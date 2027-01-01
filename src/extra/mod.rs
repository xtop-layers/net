//! Cached layer-only samples (connections and neighbour table).

mod sample;
mod types;

use std::time::{Duration, Instant};

pub(crate) use types::{ConnectionRow, NeighborRow};

#[derive(Clone, Debug, Default)]
pub(crate) struct ExtraData {
    connections: Vec<ConnectionRow>,
    neighbors: Vec<NeighborRow>,
    error: Option<String>,
    sampled_at: Option<Instant>,
}

impl ExtraData {
    pub(crate) fn refresh_if_stale(&mut self, interval_ms: u64) {
        if interval_ms == 0 {
            return;
        }
        let stale = self
            .sampled_at
            .is_none_or(|at| at.elapsed() >= Duration::from_millis(interval_ms));
        if stale {
            self.refresh();
        }
    }

    pub(crate) fn refresh(&mut self) {
        match sample::sample() {
            Ok((connections, neighbors)) => {
                self.connections = connections;
                self.neighbors = neighbors;
                self.error = None;
            }
            Err(error) => self.error = Some(error),
        }
        self.sampled_at = Some(Instant::now());
    }

    pub(crate) fn connections(&self) -> &[ConnectionRow] {
        &self.connections
    }

    pub(crate) fn neighbors(&self) -> &[NeighborRow] {
        &self.neighbors
    }

    pub(crate) fn connection_count(&self) -> usize {
        self.connections.len()
    }

    pub(crate) fn listening_count(&self) -> usize {
        self.connections
            .iter()
            .filter(|row| row.state.eq_ignore_ascii_case("listen"))
            .count()
    }

    pub(crate) fn neighbor_count(&self) -> usize {
        self.neighbors.len()
    }

    pub(crate) fn tcp_count(&self) -> usize {
        self.connections
            .iter()
            .filter(|row| row.protocol.to_ascii_lowercase().starts_with("tcp"))
            .count()
    }

    pub(crate) fn udp_count(&self) -> usize {
        self.connections
            .iter()
            .filter(|row| row.protocol.to_ascii_lowercase().starts_with("udp"))
            .count()
    }

    pub(crate) fn router_count(&self) -> usize {
        self.neighbors.iter().filter(|row| row.router).count()
    }

    pub(crate) fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }
}
