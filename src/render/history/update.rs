use std::collections::{HashMap, VecDeque};

use xtop_addon_api::model::NetworkInfo;

use super::{History, Prev};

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
        let elapsed = self
            .prev
            .as_ref()
            .map(|prev| unix_time.saturating_sub(prev.unix_time))
            .filter(|elapsed| *elapsed > 0)
            .unwrap_or(1) as f64;
        let mut total_rx_rate = 0.0;
        let mut total_tx_rate = 0.0;
        let mut next_rx = HashMap::with_capacity(networks.len());
        let mut next_tx = HashMap::with_capacity(networks.len());
        self.packet_rates.clear();
        for net in networks {
            let (rx_prev, tx_prev) = self
                .prev
                .as_ref()
                .map(|prev| {
                    (
                        prev.rx_packets
                            .get(&net.name)
                            .copied()
                            .unwrap_or(net.rx_packets),
                        prev.tx_packets
                            .get(&net.name)
                            .copied()
                            .unwrap_or(net.tx_packets),
                    )
                })
                .unwrap_or((net.rx_packets, net.tx_packets));
            let rx_rate = net.rx_packets.saturating_sub(rx_prev) as f64 / elapsed;
            let tx_rate = net.tx_packets.saturating_sub(tx_prev) as f64 / elapsed;
            self.packet_rates
                .insert(net.name.clone(), (rx_rate, tx_rate));
            total_rx_rate += rx_rate;
            total_tx_rate += tx_rate;
            next_rx.insert(net.name.clone(), net.rx_packets);
            next_tx.insert(net.name.clone(), net.tx_packets);
        }
        self.last_rx_packet_rate = total_rx_rate;
        self.last_tx_packet_rate = total_tx_rate;
        push_capped(&mut self.rx_packet_rate, (x, total_rx_rate), max_points);
        push_capped(&mut self.tx_packet_rate, (x, total_tx_rate), max_points);
        self.prev = Some(Prev {
            unix_time,
            rx_packets: next_rx,
            tx_packets: next_tx,
        });
    }
}

fn push_capped(queue: &mut VecDeque<(f64, f64)>, point: (f64, f64), max: usize) {
    queue.push_back(point);
    while queue.len() > max.max(2) {
        queue.pop_front();
    }
}
