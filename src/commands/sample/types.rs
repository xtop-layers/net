use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub(crate) struct InterfaceSample {
    pub name: String,
    pub state: String,
    pub carrier: Option<bool>,
    pub ip: Vec<String>,
    pub mac: String,
    pub rx_bytes: u64,
    pub tx_bytes: u64,
    pub rx_packets: u64,
    pub tx_packets: u64,
    pub rx_errors: u64,
    pub tx_errors: u64,
    pub rx_dropped: u64,
    pub tx_dropped: u64,
    pub mtu: u64,
    pub link_speed_bps: Option<u64>,
    pub wireless_ssid: Option<String>,
    pub wireless_signal_dbm: Option<i32>,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct RouteSample {
    pub destination: String,
    pub gateway: String,
    pub interface: String,
    pub metric: Option<u32>,
    pub prefix_length: Option<u8>,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct ProcessSample {
    pub pid: u32,
    pub name: String,
    pub rx_bytes: u64,
    pub tx_bytes: u64,
    pub total_bytes: u64,
    pub tcp_sockets: usize,
}
