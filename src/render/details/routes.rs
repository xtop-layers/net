use xtop_addon_api::model::SystemSnapshot;
use xtop_addon_api::widget::Align;
use xtop_layer_api::scene::{SceneNode, Size, TableNode, TableRow};

use super::super::widgets::{cell, col, empty_text, panel};

pub(super) fn node(snapshot: &SystemSnapshot) -> SceneNode {
    if snapshot.details.routes.is_empty() {
        return panel("Routes".to_string(), empty_text("No routes"));
    }
    let columns = vec![
        col("DESTINATION", None, Align::Left),
        col("GATEWAY", None, Align::Left),
        col("IFACE", Some(Size::Fixed(10)), Align::Left),
        col("METRIC", Some(Size::Fixed(6)), Align::Right),
    ];
    let rows = snapshot
        .details
        .routes
        .iter()
        .take(8)
        .map(|route| TableRow {
            cells: vec![
                cell(&route.destination, None),
                cell(&route.gateway, None),
                cell(&route.interface, None),
                cell(
                    &route
                        .metric
                        .map(|metric| metric.to_string())
                        .unwrap_or_else(|| "-".into()),
                    None,
                ),
            ],
        })
        .collect();
    panel(
        "Routes".to_string(),
        SceneNode::Table(TableNode {
            columns,
            rows,
            selected: None,
            style: None,
        }),
    )
}
