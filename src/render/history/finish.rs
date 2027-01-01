use std::collections::HashMap;

use super::counters::push_capped;
use super::types::{Counters, History, Prev};

impl History {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn finish_rates(
        &mut self,
        x: f64,
        rx_packets: f64,
        tx_packets: f64,
        errors: f64,
        drops: f64,
        max_points: usize,
        unix_time: u64,
        counters: HashMap<String, Counters>,
    ) {
        self.last_rx_packet_rate = rx_packets;
        self.last_tx_packet_rate = tx_packets;
        self.last_rx_error_rate = self.rates.values().map(|r| r.rx_errors).sum();
        self.last_tx_error_rate = self.rates.values().map(|r| r.tx_errors).sum();
        self.last_rx_drop_rate = self.rates.values().map(|r| r.rx_dropped).sum();
        self.last_tx_drop_rate = self.rates.values().map(|r| r.tx_dropped).sum();
        push_capped(&mut self.rx_packet_rate, (x, rx_packets), max_points);
        push_capped(&mut self.tx_packet_rate, (x, tx_packets), max_points);
        push_capped(
            &mut self.packet_rate,
            (x, rx_packets + tx_packets),
            max_points,
        );
        push_capped(&mut self.error_drop_rate, (x, errors + drops), max_points);
        self.prev = Some(Prev {
            unix_time,
            counters,
        });
    }
}
