//! Wide interface table layout.

mod rows;

use std::collections::HashMap;

use xtop_addon_api::model::{NetworkDetails, NetworkInfo};
use xtop_addon_api::widget::Align;
use xtop_layer_api::scene::{Size, TableColumn, TableRow};

use super::super::config::Config;
use super::super::history::History;
use super::text::col;

pub(super) fn build(
    networks: &[&NetworkInfo],
    details: &HashMap<&str, &NetworkDetails>,
    history: &History,
    cfg: &Config,
) -> (Vec<TableColumn>, Vec<TableRow>) {
    let mut columns = vec![
        col("IFACE", None, Align::Left),
        col("STATE", Some(Size::Fixed(8)), Align::Left),
        col("IP", None, Align::Left),
        col("RX/s", Some(Size::Fixed(10)), Align::Right),
        col("TX/s", Some(Size::Fixed(10)), Align::Right),
        col("PKT RX/s", Some(Size::Fixed(9)), Align::Right),
        col("PKT TX/s", Some(Size::Fixed(9)), Align::Right),
        col("RX TOTAL", Some(Size::Fixed(10)), Align::Right),
        col("TX TOTAL", Some(Size::Fixed(10)), Align::Right),
    ];
    if cfg.show_errors {
        columns.push(col("ERR/DROP", Some(Size::Fixed(8)), Align::Right));
    }
    columns.push(col("LINK", None, Align::Left));
    columns.push(col("HIST", Some(Size::Fixed(8)), Align::Left));
    (columns, rows::build(networks, details, history, cfg))
}
