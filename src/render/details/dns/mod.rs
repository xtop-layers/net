//! DNS panel with grouping, markers and `/etc/resolv.conf` details.

mod servers;

use xtop_addon_api::model::SystemSnapshot;
use xtop_addon_api::widget::Align;
use xtop_layer_api::scene::{SceneNode, SceneStyle, TextNode, TextSpan, ThemeColor};

use super::super::widgets::panel;
use super::resolv;

pub(super) fn node(snapshot: &SystemSnapshot) -> SceneNode {
    let servers = &snapshot.details.dns_servers;
    let groups = servers::classify(servers);
    let mut lines = Vec::new();
    if servers.is_empty() {
        lines.push("DNS: none".to_string());
    } else {
        lines.push(format!(
            "DNS {} · v4 {} · v6 {} · priv {} · dup {}",
            servers.len(),
            groups.v4.len(),
            groups.v6.len(),
            groups.private,
            groups.duplicates
        ));
        if !groups.v4.is_empty() {
            lines.push(format!("v4: {}", groups.v4.join(", ")));
        }
        if !groups.v6.is_empty() {
            lines.push(format!("v6: {}", groups.v6.join(", ")));
        }
    }
    let info = resolv::load();
    lines.push(format!(
        "Search: {}",
        if info.search.is_empty() {
            "-".to_string()
        } else {
            info.search.join(" ")
        }
    ));
    lines.push(format!(
        "Options: {}",
        if info.options.is_empty() {
            "-".to_string()
        } else {
            info.options.join(" ")
        }
    ));
    lines.push(if info.readable {
        format!("Resolver: {}", info.source)
    } else {
        format!("Resolver: {} (unavailable)", info.source)
    });
    let mut spans = Vec::new();
    for (index, line) in lines.into_iter().enumerate() {
        if index > 0 {
            spans.push(span("\n", ThemeColor::Dim));
        }
        let color = if line.starts_with("Resolver:") && !info.readable {
            ThemeColor::Indexed(1)
        } else {
            ThemeColor::Foreground
        };
        spans.push(span(&line, color));
    }
    panel(
        "DNS and links".to_string(),
        SceneNode::Text(TextNode {
            spans,
            style: None,
            align: Align::Left,
            wrap: true,
        }),
    )
}

fn span(text: &str, color: ThemeColor) -> TextSpan {
    TextSpan {
        text: text.to_string(),
        style: Some(SceneStyle {
            fg: Some(color),
            ..Default::default()
        }),
    }
}
