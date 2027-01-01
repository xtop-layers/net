use std::collections::HashMap;

use xtop_addon_api::model::{NetworkDetails, NetworkInfo};
use xtop_layer_api::scene::{TableRow, ThemeColor};

use super::super::super::config::Config;
use super::super::super::format;
use super::super::super::history::History;
use super::super::super::widgets::fg;
use super::super::text::{cell, errors, ip_text, link_text, state_text};

pub(super) fn build(
    networks: &[&NetworkInfo],
    details: &HashMap<&str, &NetworkDetails>,
    history: &History,
    cfg: &Config,
) -> Vec<TableRow> {
    networks
        .iter()
        .map(|net| {
            let detail = details.get(net.name.as_str()).copied();
            let (rx_pkts, tx_pkts) = history.packet_rates(&net.name);
            let mut cells = vec![
                cell(&net.name, None),
                cell(&state_text(detail), None),
                cell(&ip_text(net), None),
                cell(&format::rate(net.rx_speed), fg(ThemeColor::Accent)),
                cell(&format::rate(net.tx_speed), fg(ThemeColor::Accent)),
                cell(&format::pps(rx_pkts), None),
                cell(&format::pps(tx_pkts), None),
                cell(&format::bytes(net.received), None),
                cell(&format::bytes(net.transmitted), None),
            ];
            if cfg.show_errors {
                cells.push(cell(&format::count(errors(net)), None));
            }
            cells.push(cell(&link_text(net, detail, details), None));
            let (rx_history, _) = history.iface_values(&net.name);
            cells.push(cell(&format::mini_sparkline(&rx_history, 8), None));
            TableRow { cells }
        })
        .collect()
}
