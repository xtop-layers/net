//! Sockets and neighbours scene.

use xtop_addon_api::model::SystemSnapshot;
use xtop_layer_api::scene::{Scene, SceneNode, Size, SplitChild, SplitDirection, SplitNode};
use xtop_layer_api::LayerTheme;

use crate::app::NetLayer;

use super::super::config::Config;
use super::super::layout::Plan;
use super::super::{overview, sockets};

pub(crate) fn sockets(
    layer: &NetLayer,
    snapshot: &SystemSnapshot,
    theme: &LayerTheme,
    cfg: &Config,
    plan: &Plan,
) -> Scene {
    let summary_height = if plan.compact {
        4u16
    } else {
        cfg.summary_height.clamp(4, 12)
    };
    let summary = overview::node(
        snapshot,
        &layer.history,
        theme,
        &layer.extra,
        cfg,
        plan.compact,
    );
    let children = vec![
        SplitChild {
            size: Size::Fixed(summary_height),
            min: Some(4),
            max: None,
            node: summary,
        },
        SplitChild {
            size: Size::Percent(50),
            min: Some(4),
            max: None,
            node: sockets::connections(&layer.extra, theme),
        },
        SplitChild {
            size: Size::Fill,
            min: Some(4),
            max: None,
            node: sockets::neighbors(&layer.extra, theme),
        },
    ];
    Scene::new(SceneNode::Split(SplitNode {
        direction: SplitDirection::Vertical,
        children,
    }))
}
