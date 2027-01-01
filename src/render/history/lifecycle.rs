use std::collections::{HashMap, VecDeque};

use super::types::History;

impl History {
    pub(crate) fn new() -> Self {
        Self {
            rx_speed: VecDeque::new(),
            tx_speed: VecDeque::new(),
            rx_packet_rate: VecDeque::new(),
            tx_packet_rate: VecDeque::new(),
            packet_rate: VecDeque::new(),
            error_drop_rate: VecDeque::new(),
            last_rx_packet_rate: 0.0,
            last_tx_packet_rate: 0.0,
            last_rx_error_rate: 0.0,
            last_tx_error_rate: 0.0,
            last_rx_drop_rate: 0.0,
            last_tx_drop_rate: 0.0,
            peak_rx_speed: 0.0,
            peak_tx_speed: 0.0,
            rates: HashMap::new(),
            iface_history: HashMap::new(),
            prev: None,
        }
    }

    pub(crate) fn clear(&mut self) {
        self.rx_speed.clear();
        self.tx_speed.clear();
        self.rx_packet_rate.clear();
        self.tx_packet_rate.clear();
        self.packet_rate.clear();
        self.error_drop_rate.clear();
        self.rates.clear();
        self.iface_history.clear();
        self.last_rx_packet_rate = 0.0;
        self.last_tx_packet_rate = 0.0;
        self.last_rx_error_rate = 0.0;
        self.last_tx_error_rate = 0.0;
        self.last_rx_drop_rate = 0.0;
        self.last_tx_drop_rate = 0.0;
        self.peak_rx_speed = 0.0;
        self.peak_tx_speed = 0.0;
        self.prev = None;
    }
}
