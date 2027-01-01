use xtop_addon_api::model::{NetworkDetails, NetworkInfo};

use super::super::super::format;
use super::super::super::history::History;
use super::values::{addresses, bad_pct, state_text};

pub(super) fn build(
    net: &NetworkInfo,
    detail: Option<&NetworkDetails>,
    history: &History,
) -> Vec<String> {
    let state = state_text(detail);
    let carrier = match detail.and_then(|detail| detail.carrier) {
        Some(true) => "up",
        Some(false) => "down",
        None => "-",
    };
    let duplex = detail
        .and_then(|detail| detail.duplex.as_deref())
        .unwrap_or("-");
    let changes = detail
        .and_then(|detail| detail.carrier_changes)
        .map(|value| value.to_string())
        .unwrap_or_else(|| "-".to_string());
    let mac = detail
        .map(|detail| detail.mac.as_str())
        .filter(|mac| !mac.is_empty())
        .unwrap_or("-");
    let speed = net
        .link_speed_bps
        .map(format::link_speed)
        .unwrap_or_else(|| "-".to_string());
    let (v4, v6) = addresses(net);
    let rates = history.rates(&net.name).unwrap_or_default();
    let rx_util = format::link_utilization(net.rx_speed, net.link_speed_bps)
        .map(format::pct)
        .unwrap_or_else(|| "-".to_string());
    let tx_util = format::link_utilization(net.tx_speed, net.link_speed_bps)
        .map(format::pct)
        .unwrap_or_else(|| "-".to_string());
    let (rx_history, tx_history) = history.iface_values(&net.name);
    let rx_hist = format::mini_sparkline(&rx_history, 8);
    let tx_hist = format::mini_sparkline(&tx_history, 8);
    vec![
        format!(
            "{} {state}  carrier {carrier}  duplex {duplex}  mtu {}  speed {speed}  changes {changes}",
            net.name, net.mtu
        ),
        format!("ipv4 {v4}  ipv6 {v6}  mac {mac}"),
        format!(
            "rx {} ({}p)  tx {} ({}p)  mcast ⇣{} ⇡{}  collisions {}",
            format::bytes(net.received),
            format::count(net.rx_packets),
            format::bytes(net.transmitted),
            format::count(net.tx_packets),
            format::count(net.multicast_rx),
            format::count(net.multicast_tx),
            format::count(net.collisions)
        ),
        format!(
            "err ⇣{} ⇡{}  drop ⇣{} ⇡{} {}  pkts ⇣{} ⇡{}  err/s {}  drop/s {}",
            format::count(net.rx_errors),
            format::count(net.tx_errors),
            format::count(net.rx_dropped),
            format::count(net.tx_dropped),
            format::pct(bad_pct(net)),
            format::pps(rates.rx_packets),
            format::pps(rates.tx_packets),
            format::rate(rates.rx_errors + rates.tx_errors),
            format::rate(rates.rx_dropped + rates.tx_dropped)
        ),
        format!(
            "util ⇣{rx_util} ⇡{tx_util}  avg pkt ⇣{} ⇡{}  avg ⇣{} ⇡{}",
            format::avg_packet(net.received, net.rx_packets),
            format::avg_packet(net.transmitted, net.tx_packets),
            format::rate(history.avg_rx_speed()),
            format::rate(history.avg_tx_speed())
        ),
        format!(
            "peak ⇣{} ⇡{}  hist rx {rx_hist}  hist tx {tx_hist}",
            format::rate(history.peak_rx_speed),
            format::rate(history.peak_tx_speed)
        ),
    ]
}
