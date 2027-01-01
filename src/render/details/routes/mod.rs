use xtop_addon_api::model::{RouteInfo, SystemSnapshot};
use xtop_addon_api::widget::Align;
use xtop_layer_api::scene::{
    SceneNode, Size, SplitChild, SplitDirection, SplitNode, TableNode, TextNode,
};

use super::super::format;
use super::super::widgets::{col, empty_text, panel};
use rows::rows;

mod rows;

pub(super) fn node(snapshot: &SystemSnapshot) -> SceneNode {
    if snapshot.details.routes.is_empty() {
        return panel("Routes".to_string(), empty_text("No routes"));
    }
    let mut routes: Vec<&RouteInfo> = snapshot.details.routes.iter().collect();
    routes.sort_by_key(|route| {
        let default = format::is_default_route(&route.destination, route.prefix_length);
        let family = if format::route_family(&route.destination, &route.gateway) == "IPv4" {
            0u8
        } else {
            1u8
        };
        (
            family,
            !default,
            route.metric.unwrap_or(u32::MAX),
            route.destination.clone(),
        )
    });
    let v4 = routes
        .iter()
        .filter(|route| format::route_family(&route.destination, &route.gateway) == "IPv4")
        .count();
    let v6 = routes.len() - v4;
    let default = routes
        .iter()
        .find(|route| format::is_default_route(&route.destination, route.prefix_length))
        .map(|route| {
            format!(
                "via {} dev {} metric {}",
                route.gateway,
                route.interface,
                route
                    .metric
                    .map(|value| value.to_string())
                    .unwrap_or_else(|| "-".to_string())
            )
        })
        .unwrap_or_else(|| "none".to_string());
    let summary = format!("Default: {default}   IPv4 {v4} · IPv6 {v6}");
    let columns = vec![
        col("FAM", Some(Size::Fixed(3)), Align::Left),
        col("DEST", None, Align::Left),
        col("GATEWAY", None, Align::Left),
        col("IFACE", Some(Size::Fixed(10)), Align::Left),
        col("METRIC", Some(Size::Fixed(6)), Align::Right),
        col("FLAGS", Some(Size::Fixed(5)), Align::Left),
    ];
    let content = SceneNode::Split(SplitNode {
        direction: SplitDirection::Vertical,
        children: vec![
            SplitChild {
                size: Size::Fixed(1),
                min: Some(1),
                max: None,
                node: SceneNode::Text(TextNode::plain(summary)),
            },
            SplitChild {
                size: Size::Fill,
                min: Some(1),
                max: None,
                node: SceneNode::Table(TableNode {
                    columns,
                    rows: rows(&routes),
                    selected: None,
                    style: None,
                }),
            },
        ],
    });
    panel("Routes".to_string(), content)
}
