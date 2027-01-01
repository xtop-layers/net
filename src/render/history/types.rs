use std::collections::{HashMap, VecDeque};

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct IfaceRates {
    pub rx_packets: f64,
    pub tx_packets: f64,
    pub rx_errors: f64,
    pub tx_errors: f64,
    pub rx_dropped: f64,
    pub tx_dropped: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Counters {
    pub rx_packets: u64,
    pub tx_packets: u64,
    pub rx_errors: u64,
    pub tx_errors: u64,
    pub rx_dropped: u64,
    pub tx_dropped: u64,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct IfaceHistory {
    pub rx: VecDeque<f64>,
    pub tx: VecDeque<f64>,
}

pub(crate) struct Prev {
    pub unix_time: u64,
    pub counters: HashMap<String, Counters>,
}

pub(crate) struct History {
    pub rx_speed: VecDeque<(f64, f64)>,
    pub tx_speed: VecDeque<(f64, f64)>,
    pub rx_packet_rate: VecDeque<(f64, f64)>,
    pub tx_packet_rate: VecDeque<(f64, f64)>,
    pub packet_rate: VecDeque<(f64, f64)>,
    pub error_drop_rate: VecDeque<(f64, f64)>,
    pub last_rx_packet_rate: f64,
    pub last_tx_packet_rate: f64,
    pub last_rx_error_rate: f64,
    pub last_tx_error_rate: f64,
    pub last_rx_drop_rate: f64,
    pub last_tx_drop_rate: f64,
    pub peak_rx_speed: f64,
    pub peak_tx_speed: f64,
    pub rates: HashMap<String, IfaceRates>,
    pub iface_history: HashMap<String, IfaceHistory>,
    pub prev: Option<Prev>,
}

impl Default for History {
    fn default() -> Self {
        Self::new()
    }
}
