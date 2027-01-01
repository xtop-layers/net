use std::collections::HashMap;

use xtop_addon_api::model::NetworkInfo;

use super::counters::{push_capped, push_f64};
use super::types::{Counters, History};

impl History {
    pub(crate) fn update(
        &mut self,
        networks: &[NetworkInfo],
        tick: u64,
        unix_time: u64,
        max_points: usize,
    ) {
        let x = tick as f64;
        let rx_speed: f64 = networks.iter().map(|net| net.rx_speed).sum();
        let tx_speed: f64 = networks.iter().map(|net| net.tx_speed).sum();
        push_capped(&mut self.rx_speed, (x, rx_speed), max_points);
        push_capped(&mut self.tx_speed, (x, tx_speed), max_points);
        if rx_speed.is_finite() {
            self.peak_rx_speed = self.peak_rx_speed.max(rx_speed);
        }
        if tx_speed.is_finite() {
            self.peak_tx_speed = self.peak_tx_speed.max(tx_speed);
        }
        let elapsed = self
            .prev
            .as_ref()
            .map(|prev| unix_time.saturating_sub(prev.unix_time))
            .filter(|elapsed| *elapsed > 0)
            .unwrap_or(1) as f64;
        let prev = self.prev.as_ref();
        self.rates.clear();
        let mut next_counters = HashMap::with_capacity(networks.len());
        let mut next_history = HashMap::with_capacity(networks.len());
        let (mut rx_packets, mut tx_packets, mut errors, mut drops) = (0.0, 0.0, 0.0, 0.0);
        for net in networks {
            let counters = Counters::from_net(net);
            let rates = prev
                .and_then(|prev| prev.counters.get(&net.name).copied())
                .map(|previous| counters.delta(previous, elapsed))
                .unwrap_or_default();
            rx_packets += rates.rx_packets;
            tx_packets += rates.tx_packets;
            errors += rates.rx_errors + rates.tx_errors;
            drops += rates.rx_dropped + rates.tx_dropped;
            self.rates.insert(net.name.clone(), rates);
            next_counters.insert(net.name.clone(), counters);
            let mut iface = self.iface_history.remove(&net.name).unwrap_or_default();
            push_f64(&mut iface.rx, net.rx_speed, max_points);
            push_f64(&mut iface.tx, net.tx_speed, max_points);
            next_history.insert(net.name.clone(), iface);
        }
        self.iface_history = next_history;
        self.finish_rates(
            x,
            rx_packets,
            tx_packets,
            errors,
            drops,
            max_points,
            unix_time,
            next_counters,
        );
    }
}
