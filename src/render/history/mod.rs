//! Rate history and per-tick packet rate calculation.

mod update;

use std::collections::{HashMap, VecDeque};

pub(crate) struct Prev {
    pub unix_time: u64,
    pub rx_packets: HashMap<String, u64>,
    pub tx_packets: HashMap<String, u64>,
}

pub(crate) struct History {
    pub rx_speed: VecDeque<(f64, f64)>,
    pub tx_speed: VecDeque<(f64, f64)>,
    pub rx_packet_rate: VecDeque<(f64, f64)>,
    pub tx_packet_rate: VecDeque<(f64, f64)>,
    pub last_rx_packet_rate: f64,
    pub last_tx_packet_rate: f64,
    pub packet_rates: HashMap<String, (f64, f64)>,
    pub prev: Option<Prev>,
}

impl History {
    pub(crate) fn new() -> Self {
        Self {
            rx_speed: VecDeque::new(),
            tx_speed: VecDeque::new(),
            rx_packet_rate: VecDeque::new(),
            tx_packet_rate: VecDeque::new(),
            last_rx_packet_rate: 0.0,
            last_tx_packet_rate: 0.0,
            packet_rates: HashMap::new(),
            prev: None,
        }
    }

    pub(crate) fn clear(&mut self) {
        self.rx_speed.clear();
        self.tx_speed.clear();
        self.rx_packet_rate.clear();
        self.tx_packet_rate.clear();
        self.last_rx_packet_rate = 0.0;
        self.last_tx_packet_rate = 0.0;
        self.packet_rates.clear();
        self.prev = None;
    }

    pub(crate) fn packet_rates(&self, name: &str) -> (f64, f64) {
        self.packet_rates.get(name).copied().unwrap_or((0.0, 0.0))
    }

    pub(crate) fn rx_values(&self) -> Vec<f64> {
        self.rx_speed.iter().map(|(_, value)| *value).collect()
    }

    pub(crate) fn tx_values(&self) -> Vec<f64> {
        self.tx_speed.iter().map(|(_, value)| *value).collect()
    }
}
