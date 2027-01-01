use xtop_addon_api::model::RouteInfo;
use xtop_layer_api::scene::{SceneStyle, TableRow, ThemeColor};

use super::super::super::format;
use super::super::super::widgets::cell;

pub(super) fn rows(routes: &[&RouteInfo]) -> Vec<TableRow> {
    routes
        .iter()
        .take(16)
        .map(|route| {
            let default = format::is_default_route(&route.destination, route.prefix_length);
            let destination = if default {
                "default".to_string()
            } else if let Some(prefix) = route.prefix_length {
                if route.destination.contains('/') {
                    route.destination.clone()
                } else {
                    format!("{}/{}", route.destination, prefix)
                }
            } else {
                route.destination.clone()
            };
            let style = default.then(|| SceneStyle {
                fg: Some(ThemeColor::Accent),
                bold: true,
                ..Default::default()
            });
            let family = if format::route_family(&route.destination, &route.gateway) == "IPv4" {
                "v4"
            } else {
                "v6"
            };
            TableRow {
                cells: vec![
                    cell(family, None),
                    cell(&destination, style.clone()),
                    cell(&route.gateway, style),
                    cell(&route.interface, None),
                    cell(
                        &route
                            .metric
                            .map(|metric| metric.to_string())
                            .unwrap_or_else(|| "-".into()),
                        None,
                    ),
                    cell(&format::route_flags(route.flags), None),
                ],
            }
        })
        .collect()
}
