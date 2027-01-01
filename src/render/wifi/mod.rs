//! Wi-Fi, wired link and listening-socket panel.

mod lines;

use xtop_addon_api::model::SystemSnapshot;
use xtop_addon_api::widget::Align;
use xtop_layer_api::scene::{SceneNode, SceneStyle, TextNode, TextSpan};
use xtop_layer_api::LayerTheme;

use crate::extra::ExtraData;

use super::config::Config;
use super::widgets::panel;

pub(crate) fn node(
    snapshot: &SystemSnapshot,
    _theme: &LayerTheme,
    cfg: &Config,
    extra: &ExtraData,
) -> SceneNode {
    let lines = lines::build(snapshot, cfg, extra);
    let mut spans = Vec::new();
    for (index, line) in lines.into_iter().enumerate() {
        if index > 0 {
            spans.push(TextSpan {
                text: "\n".to_string(),
                style: Some(SceneStyle::fg(xtop_layer_api::scene::ThemeColor::Dim)),
            });
        }
        spans.push(TextSpan {
            text: line.text,
            style: Some(SceneStyle {
                fg: Some(line.color),
                ..Default::default()
            }),
        });
    }
    if spans.is_empty() {
        spans.push(TextSpan {
            text: "No wireless interfaces or links".to_string(),
            style: None,
        });
    }
    panel(
        "Wi-Fi, links & listeners".to_string(),
        SceneNode::Text(TextNode {
            spans,
            style: None,
            align: Align::Left,
            wrap: true,
        }),
    )
}
