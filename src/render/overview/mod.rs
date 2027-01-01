//! Overview panel: aggregate rates, alerts and Draw sparklines.

mod draw;
mod spans;
mod stats;

pub(crate) use stats::Stats;

use xtop_addon_api::model::SystemSnapshot;
use xtop_addon_api::widget::{Align, Border};
use xtop_layer_api::scene::{
    PanelNode, SceneNode, Size, SplitChild, SplitDirection, SplitNode, TextNode,
};
use xtop_layer_api::LayerTheme;

use crate::extra::ExtraData;

use super::config::Config;
use super::history::History;

pub(crate) fn node(
    snapshot: &SystemSnapshot,
    history: &History,
    theme: &LayerTheme,
    extra: &ExtraData,
    cfg: &Config,
    compact: bool,
) -> SceneNode {
    let stats = stats::build(snapshot, history, extra, cfg);
    let text = SceneNode::Text(TextNode {
        spans: spans::build(&stats, history, compact),
        style: None,
        align: Align::Left,
        wrap: false,
    });
    let content = SceneNode::Split(SplitNode {
        direction: SplitDirection::Horizontal,
        children: vec![
            SplitChild {
                size: Size::Percent(60),
                min: Some(24),
                max: None,
                node: text,
            },
            SplitChild {
                size: Size::Fill,
                min: Some(10),
                max: None,
                node: SceneNode::Draw(draw::build(history, theme, compact)),
            },
        ],
    });
    SceneNode::Panel(PanelNode {
        title: Some("Network overview".to_string()),
        border: Some(Border::Rounded),
        style: None,
        content: Box::new(content),
    })
}
