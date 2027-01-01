use super::super::Stats;
use crate::render::format;
use crate::render::history::History;

pub(super) struct Lines {
    pub first: String,
    pub second: String,
    pub third: String,
    pub fourth: String,
    pub fifth: String,
    pub sixth: String,
}

pub(super) fn lines(stats: &Stats, history: &History) -> Lines {
    let packets = format!(
        "⇣ {}/s ⇡ {}/s",
        format::count(history.last_rx_packet_rate.round() as u64),
        format::count(history.last_tx_packet_rate.round() as u64)
    );
    let bad = stats.errors.saturating_add(stats.dropped);
    let total_packets = stats.rx_packets.saturating_add(stats.tx_packets);
    let bad_pct = if total_packets == 0 {
        0.0
    } else {
        bad as f64 * 100.0 / total_packets as f64
    };
    let first = format!(
        "⇣{} ⇡{}  pkt/s {packets}  err/drop {} ({})",
        format::rate_short(stats.rx_speed),
        format::rate_short(stats.tx_speed),
        format::pct(bad_pct),
        format::rate_short(history.last_error_drop_rate())
    );
    let second = format!(
        "tot ⇣ {} ({}p)  ⇡ {} ({}p)  ifaces {}/{} wifi {}",
        format::bytes(stats.rx_total),
        format::count(stats.rx_packets),
        format::bytes(stats.tx_total),
        format::count(stats.tx_packets),
        stats.active,
        stats.total,
        stats.wireless
    );
    let third = format!("default {}", stats.default.as_deref().unwrap_or("none"));
    let fourth = format!(
        "avg ⇣{} ⇡{}  peak ⇣{} ⇡{}  pkt ⇣{} ⇡{}",
        format::rate_short(history.avg_rx_speed()),
        format::rate_short(history.avg_tx_speed()),
        format::rate_short(history.peak_rx_speed),
        format::rate_short(history.peak_tx_speed),
        format::avg_packet(stats.rx_total, stats.rx_packets),
        format::avg_packet(stats.tx_total, stats.tx_packets)
    );
    let fifth = if stats.alerts.is_empty() {
        "alerts: none".to_string()
    } else {
        let shown: Vec<&str> = stats.alerts.iter().take(3).map(String::as_str).collect();
        let suffix = if stats.alerts.len() > 3 {
            format!(" (+{})", stats.alerts.len() - 3)
        } else {
            String::new()
        };
        format!("WARN: {}{suffix}", shown.join("; "))
    };
    let sixth = format!(
        "sock {} ({}L tcp {} udp {})  nbr {} ({}R)",
        stats.connections, stats.listening, stats.tcp, stats.udp, stats.neighbors, stats.routers
    );
    Lines {
        first,
        second,
        third,
        fourth,
        fifth,
        sixth,
    }
}
