use xtop_addon_api::model::SystemSnapshot;

use super::super::config::Config;
use super::super::format;
use super::super::history::History;

pub(super) fn push(
    snapshot: &SystemSnapshot,
    history: &History,
    cfg: &Config,
    alerts: &mut Vec<String>,
) {
    let packets: u64 = snapshot
        .networks
        .iter()
        .map(|net| net.rx_packets.saturating_add(net.tx_packets))
        .sum();
    let bad: u64 = snapshot
        .networks
        .iter()
        .map(|net| {
            net.rx_errors
                .saturating_add(net.tx_errors)
                .saturating_add(net.rx_dropped)
                .saturating_add(net.tx_dropped)
        })
        .sum();
    let bad_pct = if packets == 0 {
        0.0
    } else {
        bad as f64 * 100.0 / packets as f64
    };
    let bad_rate = history.last_error_drop_rate();
    if bad_rate > 0.0 || (bad > 0 && bad_pct >= cfg.error_pct) {
        let label = if bad_rate > 0.0 { "rising" } else { "high" };
        alerts.push(format!(
            "errors/drops {label} ({}, {})",
            format::rate(bad_rate),
            format::pct(bad_pct)
        ));
    }
    for net in &snapshot.networks {
        if net.name == "lo" {
            continue;
        }
        let rx = format::link_utilization(net.rx_speed, net.link_speed_bps).unwrap_or(0.0);
        let tx = format::link_utilization(net.tx_speed, net.link_speed_bps).unwrap_or(0.0);
        let worst = rx.max(tx);
        if worst >= f64::from(cfg.saturation_pct) {
            alerts.push(format!(
                "{}: link saturated ({})",
                net.name,
                format::pct(worst)
            ));
        }
    }
}
