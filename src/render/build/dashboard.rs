//! Dashboard scene with overview, interfaces, detail, processes, routes and DNS.

use xtop_addon_api::model::SystemSnapshot;
use xtop_layer_api::scene::{Scene, SceneNode, Size, SplitChild, SplitDirection, SplitNode};
use xtop_layer_api::LayerTheme;

use crate::app::NetLayer;

use super::super::config::Config;
use super::super::layout::Plan;
use super::super::processes::ProcessRow;
use super::super::{iface_detail, interfaces, overview, processes, wifi};
use super::{bottom, child};

#[allow(clippy::too_many_arguments)]
pub(crate) fn dashboard(
    layer: &NetLayer,
    snapshot: &SystemSnapshot,
    theme: &LayerTheme,
    cfg: &Config,
    plan: &Plan,
    rows: &[ProcessRow],
    selected: Option<usize>,
    width: u16,
) -> Scene {
    let mut children = Vec::new();
    children.push(child(
        Size::Fixed(plan.summary_height),
        Some(plan.summary_height.min(3)),
        overview::node(
            snapshot,
            &layer.history,
            theme,
            &layer.extra,
            cfg,
            plan.compact,
        ),
    ));
    let iface_rows = plan.interfaces_height.saturating_sub(3).max(1) as usize;
    children.push(child(
        Size::Fixed(plan.interfaces_height),
        Some(3),
        interfaces::node(
            snapshot,
            &layer.history,
            theme,
            cfg,
            plan.compact,
            width,
            layer.selected_iface,
            iface_rows,
        ),
    ));
    if plan.show_iface_detail {
        let detail = iface_detail::node(snapshot, &layer.history, cfg, layer.selected_iface);
        let node = if plan.show_wifi {
            SceneNode::Split(SplitNode {
                direction: SplitDirection::Horizontal,
                children: vec![
                    SplitChild {
                        size: Size::Percent(62),
                        min: Some(32),
                        max: None,
                        node: detail,
                    },
                    SplitChild {
                        size: Size::Fill,
                        min: Some(24),
                        max: None,
                        node: wifi::node(snapshot, theme, cfg, &layer.extra),
                    },
                ],
            })
        } else {
            detail
        };
        children.push(child(Size::Fixed(plan.iface_height), Some(5), node));
    }
    let process_rows = if plan.compact {
        plan.processes_height.saturating_sub(3)
    } else {
        plan.processes_height.saturating_sub(5)
    }
    .max(1) as usize;
    children.push(child(
        if plan.show_details {
            Size::Fixed(plan.processes_height)
        } else {
            Size::Fill
        },
        Some(3),
        processes::node(rows, selected, theme, plan.compact, width, process_rows),
    ));
    bottom::push(&mut children, layer, snapshot, theme, cfg, plan);
    Scene::new(SceneNode::Split(SplitNode {
        direction: SplitDirection::Vertical,
        children,
    }))
}
