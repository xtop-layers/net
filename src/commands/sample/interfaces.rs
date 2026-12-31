use sinf::network::Networks;

use super::InterfaceSample;

pub(crate) fn interfaces() -> Result<Vec<InterfaceSample>, String> {
    let networks = Networks::new_with_refreshed_list().map_err(|error| error.to_string())?;
    let mut out = Vec::new();
    for (name, data) in networks.iter() {
        let wireless = data.wireless();
        out.push(InterfaceSample {
            name: name.to_string_lossy().to_string(),
            state: format!("{:?}", data.operational_state()),
            carrier: data.carrier(),
            ip: data
                .ip_networks()
                .iter()
                .map(|net| net.to_string())
                .collect(),
            mac: data.mac_address().to_string(),
            rx_bytes: data.total_received(),
            tx_bytes: data.total_transmitted(),
            rx_packets: data.total_packets_received(),
            tx_packets: data.total_packets_transmitted(),
            rx_errors: data.total_errors_on_received(),
            tx_errors: data.total_errors_on_transmitted(),
            rx_dropped: data.rx_dropped(),
            tx_dropped: data.tx_dropped(),
            mtu: data.mtu(),
            link_speed_bps: data
                .transmit_link_speed()
                .or_else(|| data.receive_link_speed()),
            wireless_ssid: wireless.as_ref().and_then(|w| w.ssid.clone()),
            wireless_signal_dbm: wireless.as_ref().and_then(|w| w.signal_dbm),
        });
    }
    Ok(out)
}
