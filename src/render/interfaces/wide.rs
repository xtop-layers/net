//! Wide interface table layout.

use std::collections::HashMap;

use xtop_addon_api::model::{NetworkDetails, NetworkInfo};
use xtop_addon_api::widget::Align;
use xtop_layer_api::scene::{TableColumn, TableRow, ThemeColor};

use super::super::config::Config;
use super::super::format;
use super::super::history::History;
use super::text::{cell, col, errors, ip_text, link_text, state_text};

pub(super) fn build(
    networks: &[&NetworkInfo],
    details: &HashMap<&str, &NetworkDetails>,
    history: &History,
    cfg: &Config,
) -> (Vec<TableColumn>, Vec<TableRow>) {
    let mut columns = vec![
        col("IFACE", None, Align::Left),
        col(
            "STATE",
            Some(xtop_layer_api::scene::Size::Fixed(8)),
            Align::Left,
        ),
        col("IP", None, Align::Left),
        col(
            "RX/s",
            Some(xtop_layer_api::scene::Size::Fixed(10)),
            Align::Right,
        ),
        col(
            "TX/s",
            Some(xtop_layer_api::scene::Size::Fixed(10)),
            Align::Right,
        ),
        col(
            "PKT RX/s",
            Some(xtop_layer_api::scene::Size::Fixed(9)),
            Align::Right,
        ),
        col(
            "PKT TX/s",
            Some(xtop_layer_api::scene::Size::Fixed(9)),
            Align::Right,
        ),
        col(
            "RX TOTAL",
            Some(xtop_layer_api::scene::Size::Fixed(10)),
            Align::Right,
        ),
        col(
            "TX TOTAL",
            Some(xtop_layer_api::scene::Size::Fixed(10)),
            Align::Right,
        ),
    ];
    if cfg.show_errors {
        columns.push(col(
            "ERR/DROP",
            Some(xtop_layer_api::scene::Size::Fixed(8)),
            Align::Right,
        ));
    }
    columns.push(col("LINK", None, Align::Left));
    let rows = networks
        .iter()
        .map(|net| {
            let detail = details.get(net.name.as_str()).copied();
            let (rx_pkts, tx_pkts) = history.packet_rates(&net.name);
            let mut cells = vec![
                cell(&net.name, None),
                cell(&state_text(detail), None),
                cell(&ip_text(net), None),
                cell(
                    &format::rate(net.rx_speed),
                    super::super::widgets::fg(ThemeColor::Accent),
                ),
                cell(
                    &format::rate(net.tx_speed),
                    super::super::widgets::fg(ThemeColor::Accent),
                ),
                cell(&format::pps(rx_pkts), None),
                cell(&format::pps(tx_pkts), None),
                cell(&format::bytes(net.received), None),
                cell(&format::bytes(net.transmitted), None),
            ];
            if cfg.show_errors {
                cells.push(cell(&format::count(errors(net)), None));
            }
            cells.push(cell(&link_text(net, detail, details), None));
            TableRow { cells }
        })
        .collect();
    (columns, rows)
}
