use std::collections::VecDeque;

use super::types::{History, IfaceRates};

impl History {
    pub(crate) fn packet_rates(&self, name: &str) -> (f64, f64) {
        self.rates(name)
            .map(|rates| (rates.rx_packets, rates.tx_packets))
            .unwrap_or((0.0, 0.0))
    }

    pub(crate) fn rates(&self, name: &str) -> Option<IfaceRates> {
        self.rates.get(name).copied()
    }

    pub(crate) fn rx_values(&self) -> Vec<f64> {
        values(&self.rx_speed)
    }

    pub(crate) fn tx_values(&self) -> Vec<f64> {
        values(&self.tx_speed)
    }

    pub(crate) fn packet_values(&self) -> Vec<f64> {
        values(&self.packet_rate)
    }

    pub(crate) fn error_drop_values(&self) -> Vec<f64> {
        values(&self.error_drop_rate)
    }

    pub(crate) fn iface_values(&self, name: &str) -> (Vec<f64>, Vec<f64>) {
        self.iface_history
            .get(name)
            .map(|history| {
                (
                    history.rx.iter().copied().collect(),
                    history.tx.iter().copied().collect(),
                )
            })
            .unwrap_or_default()
    }

    pub(crate) fn last_error_drop_rate(&self) -> f64 {
        self.last_rx_error_rate
            + self.last_tx_error_rate
            + self.last_rx_drop_rate
            + self.last_tx_drop_rate
    }

    pub(crate) fn avg_rx_speed(&self) -> f64 {
        mean(&self.rx_speed)
    }

    pub(crate) fn avg_tx_speed(&self) -> f64 {
        mean(&self.tx_speed)
    }
}

fn values(queue: &VecDeque<(f64, f64)>) -> Vec<f64> {
    queue.iter().map(|(_, value)| *value).collect()
}

fn mean(queue: &VecDeque<(f64, f64)>) -> f64 {
    let mut sum = 0.0;
    let mut count = 0usize;
    for (_, value) in queue {
        if value.is_finite() {
            sum += *value;
            count += 1;
        }
    }
    if count == 0 {
        0.0
    } else {
        sum / count as f64
    }
}
