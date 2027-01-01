use xtop_addon_api::model::{NetworkDetails, NetworkInfo};

pub(super) fn state_text(detail: Option<&NetworkDetails>) -> String {
    match detail {
        Some(detail) if !detail.operational_state.is_empty() => detail.operational_state.clone(),
        Some(detail) => match detail.carrier {
            Some(true) => "Up".to_string(),
            Some(false) => "Down".to_string(),
            None => "-".to_string(),
        },
        None => "-".to_string(),
    }
}

pub(super) fn addresses(net: &NetworkInfo) -> (String, String) {
    let (v4, v6): (Vec<_>, Vec<_>) = net
        .ip
        .iter()
        .map(String::as_str)
        .partition(|ip| !ip.contains(':'));
    let join = |items: Vec<&str>| {
        if items.is_empty() {
            "-".to_string()
        } else {
            items.join(", ")
        }
    };
    (join(v4), join(v6))
}

pub(super) fn bad_pct(net: &NetworkInfo) -> f64 {
    let packets = net.rx_packets.saturating_add(net.tx_packets);
    let bad = net
        .rx_errors
        .saturating_add(net.tx_errors)
        .saturating_add(net.rx_dropped)
        .saturating_add(net.tx_dropped);
    if packets == 0 {
        0.0
    } else {
        bad as f64 * 100.0 / packets as f64
    }
}
