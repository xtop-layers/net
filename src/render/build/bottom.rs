//! Bottom dashboard details row, including optional sockets/neighbours panels.

use xtop_addon_api::model::SystemSnapshot;
use xtop_layer_api::scene::{SceneNode, Size, SplitChild, SplitDirection, SplitNode};
use xtop_layer_api::LayerTheme;

use crate::app::NetLayer;

use super::super::config::Config;
use super::super::layout::Plan;
use super::super::{details, sockets};
use super::child;

pub(super) fn push(
    children: &mut Vec<SplitChild>,
    layer: &NetLayer,
    snapshot: &SystemSnapshot,
    theme: &LayerTheme,
    cfg: &Config,
    plan: &Plan,
) {
    if !plan.show_details {
        return;
    }
    if !plan.show_dashboard_sockets {
        children.push(child(Size::Fill, None, details::node(snapshot, theme, cfg)));
        return;
    }
    let top = 8u16 + plan.details_height.saturating_sub(13) / 2;
    children.push(child(
        Size::Fixed(top),
        Some(4),
        details::node(snapshot, theme, cfg),
    ));
    let sockets_row = SceneNode::Split(SplitNode {
        direction: SplitDirection::Horizontal,
        children: vec![
            SplitChild {
                size: Size::Percent(58),
                min: Some(24),
                max: None,
                node: sockets::connections(&layer.extra, theme),
            },
            SplitChild {
                size: Size::Fill,
                min: Some(20),
                max: None,
                node: sockets::neighbors(&layer.extra, theme),
            },
        ],
    });
    children.push(child(Size::Fill, Some(4), sockets_row));
}
