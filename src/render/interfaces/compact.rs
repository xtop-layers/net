//! Medium and compact interface table layouts.

use std::collections::HashMap;

use xtop_addon_api::model::{NetworkDetails, NetworkInfo};
use xtop_addon_api::widget::Align;
use xtop_layer_api::scene::{Size, TableColumn, TableRow, ThemeColor};

use super::super::config::Config;
use super::super::format;
use super::super::history::History;
use super::text::{cell, col, errors, ip_text, link_text, state_text};

pub(super) fn build(
    networks: &[&NetworkInfo],
    details: &HashMap<&str, &NetworkDetails>,
    history: &History,
    cfg: &Config,
    medium: bool,
) -> (Vec<TableColumn>, Vec<TableRow>) {
    let mut columns = vec![col("IFACE", None, Align::Left)];
    if medium {
        columns.push(col("STATE", Some(Size::Fixed(8)), Align::Left));
        columns.push(col("IP", None, Align::Left));
    }
    columns.push(col("RX/s", Some(Size::Fixed(10)), Align::Right));
    columns.push(col("TX/s", Some(Size::Fixed(10)), Align::Right));
    columns.push(col("PKT/s", Some(Size::Fixed(12)), Align::Right));
    if medium {
        if cfg.show_errors {
            columns.push(col("ERR/DROP", Some(Size::Fixed(8)), Align::Right));
        }
        columns.push(col("LINK", None, Align::Left));
    }
    let rows = networks
        .iter()
        .map(|net| {
            let detail = details.get(net.name.as_str()).copied();
            let (rx_pkts, tx_pkts) = history.packet_rates(&net.name);
            let mut cells = vec![cell(&net.name, None)];
            if medium {
                cells.push(cell(&state_text(detail), None));
                cells.push(cell(&ip_text(net), None));
            }
            cells.push(cell(
                &format::rate(net.rx_speed),
                super::super::widgets::fg(ThemeColor::Accent),
            ));
            cells.push(cell(
                &format::rate(net.tx_speed),
                super::super::widgets::fg(ThemeColor::Accent),
            ));
            cells.push(cell(
                &format!("{}/{}", format::pps(rx_pkts), format::pps(tx_pkts)),
                None,
            ));
            if medium {
                if cfg.show_errors {
                    cells.push(cell(&format::count(errors(net)), None));
                }
                cells.push(cell(&link_text(net, detail, details), None));
            }
            TableRow { cells }
        })
        .collect();
    (columns, rows)
}
