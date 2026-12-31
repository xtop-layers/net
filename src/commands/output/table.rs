use crate::render::format;

use super::super::sample::InterfaceSample;

pub(super) fn render(rows: &[InterfaceSample]) -> String {
    if rows.is_empty() {
        return "No network interfaces.\n".to_string();
    }
    let headers = [
        "IFACE", "STATE", "IP", "MAC", "RX", "TX", "PKTS RX", "PKTS TX", "ERR/DROP", "MTU",
        "SPEED", "WIFI",
    ];
    let mut table = vec![headers.iter().map(|s| s.to_string()).collect::<Vec<_>>()];
    for row in rows {
        let errors = row.rx_errors + row.tx_errors + row.rx_dropped + row.tx_dropped;
        let wifi = match (&row.wireless_ssid, row.wireless_signal_dbm) {
            (Some(ssid), Some(signal)) => format!("{ssid} {signal}dBm"),
            (Some(ssid), None) => ssid.clone(),
            _ => "-".to_string(),
        };
        let speed = row
            .link_speed_bps
            .map(format::link_speed)
            .unwrap_or_else(|| "-".to_string());
        table.push(vec![
            row.name.clone(),
            row.state.clone(),
            if row.ip.is_empty() {
                "-".into()
            } else {
                row.ip.join(",")
            },
            row.mac.clone(),
            format::bytes(row.rx_bytes),
            format::bytes(row.tx_bytes),
            format::count(row.rx_packets),
            format::count(row.tx_packets),
            errors.to_string(),
            row.mtu.to_string(),
            speed,
            wifi,
        ]);
    }
    let widths: Vec<usize> = headers
        .iter()
        .enumerate()
        .map(|(index, header)| {
            table
                .iter()
                .map(|row| row[index].chars().count())
                .chain(std::iter::once(header.chars().count()))
                .max()
                .unwrap_or(0)
        })
        .collect();
    let mut out = String::new();
    for row in table {
        let cells: Vec<String> = row
            .iter()
            .zip(&widths)
            .map(|(cell, width)| format!("{cell:<width$}"))
            .collect();
        out.push_str(cells.join("  ").trim_end());
        out.push('\n');
    }
    out
}
