//! Neighbour (ARP/NDP) table panel using cached layer-local sinf samples.

use xtop_addon_api::widget::Align;
use xtop_layer_api::scene::{
    SceneNode, Size, SplitChild, SplitDirection, SplitNode, TableNode, TableRow, ThemeColor,
};
use xtop_layer_api::LayerTheme;

use crate::extra::ExtraData;

use super::super::widgets::{cell, col, empty_text, fg, panel};

pub(crate) fn node(extra: &ExtraData, _theme: &LayerTheme) -> SceneNode {
    let rows = extra.neighbors();
    if rows.is_empty() {
        let message = extra
            .error()
            .map(|error| format!("Neighbors unavailable: {error}"))
            .unwrap_or_else(|| {
                "No neighbour entries (or sampling disabled/unavailable)".to_string()
            });
        return panel("Neighbors (0)".to_string(), empty_text(&message));
    }
    let routers = rows.iter().filter(|row| row.router).count();
    let v6 = rows.iter().filter(|row| row.ip.contains(':')).count();
    let summary = SceneNode::Text(xtop_layer_api::scene::TextNode::plain(format!(
        "total {} · routers {} · IPv4 {} · IPv6 {}",
        rows.len(),
        routers,
        rows.len() - v6,
        v6
    )));
    let columns = vec![
        col("IP", None, Align::Left),
        col("MAC", Some(Size::Fixed(17)), Align::Left),
        col("IFACE", Some(Size::Fixed(10)), Align::Left),
        col("STATE", Some(Size::Fixed(11)), Align::Left),
        col("ROUTER", Some(Size::Fixed(6)), Align::Left),
    ];
    let table_rows: Vec<TableRow> = rows
        .iter()
        .take(40)
        .map(|row| {
            let style = if row.router {
                fg(ThemeColor::Accent)
            } else {
                None
            };
            TableRow {
                cells: vec![
                    cell(&row.ip, style),
                    cell(&row.mac, None),
                    cell(&row.interface, None),
                    cell(&row.state, None),
                    cell(if row.router { "yes" } else { "-" }, None),
                ],
            }
        })
        .collect();
    let table = SceneNode::Table(TableNode {
        columns,
        rows: table_rows,
        selected: None,
        style: None,
    });
    let content = SceneNode::Split(SplitNode {
        direction: SplitDirection::Vertical,
        children: vec![
            SplitChild {
                size: Size::Fixed(1),
                min: Some(1),
                max: None,
                node: summary,
            },
            SplitChild {
                size: Size::Fill,
                min: Some(1),
                max: None,
                node: table,
            },
        ],
    });
    panel(format!("Neighbors ({})", rows.len()), content)
}
