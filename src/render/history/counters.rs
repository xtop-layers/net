use std::collections::VecDeque;

use xtop_addon_api::model::NetworkInfo;

use super::types::{Counters, IfaceRates};

impl Counters {
    pub(super) fn from_net(net: &NetworkInfo) -> Self {
        Self {
            rx_packets: net.rx_packets,
            tx_packets: net.tx_packets,
            rx_errors: net.rx_errors,
            tx_errors: net.tx_errors,
            rx_dropped: net.rx_dropped,
            tx_dropped: net.tx_dropped,
        }
    }

    pub(super) fn delta(self, previous: Self, elapsed: f64) -> IfaceRates {
        let rate = |now: u64, before: u64| now.saturating_sub(before) as f64 / elapsed;
        IfaceRates {
            rx_packets: rate(self.rx_packets, previous.rx_packets),
            tx_packets: rate(self.tx_packets, previous.tx_packets),
            rx_errors: rate(self.rx_errors, previous.rx_errors),
            tx_errors: rate(self.tx_errors, previous.tx_errors),
            rx_dropped: rate(self.rx_dropped, previous.rx_dropped),
            tx_dropped: rate(self.tx_dropped, previous.tx_dropped),
        }
    }
}

pub(super) fn push_capped(queue: &mut VecDeque<(f64, f64)>, point: (f64, f64), max: usize) {
    queue.push_back(point);
    while queue.len() > max.max(2) {
        queue.pop_front();
    }
}

pub(super) fn push_f64(queue: &mut VecDeque<f64>, value: f64, max: usize) {
    queue.push_back(value);
    while queue.len() > max.max(2) {
        queue.pop_front();
    }
}
