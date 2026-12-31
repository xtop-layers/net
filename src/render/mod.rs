//! Scene renderer for the net layer.

pub(crate) mod config;
pub(crate) mod details;
pub(crate) mod format;
pub(crate) mod history;
pub(crate) mod interfaces;
mod layout;
pub(crate) mod overview;
pub(crate) mod process_list;
pub(crate) mod processes;
mod widgets;

use xtop_layer_api::scene::{Scene, SceneNode, Size, SplitChild, SplitDirection, SplitNode};
use xtop_layer_api::{LayerRequest, LayerResponse};

use super::NetLayer;

/// Render one scene response for a render request.
pub(crate) fn handle(layer: &mut NetLayer, request: &LayerRequest) -> LayerResponse {
    let id = request.id;
    let cfg = config::parse(&request.config);
    let snapshot = request.snapshot.clone().unwrap_or_default();
    let theme = request.theme.clone().unwrap_or_default();
    layer.history.update(
        &snapshot.networks,
        request.tick,
        request.unix_time,
        cfg.history,
    );
    let plan = layout::plan(
        request.size.height,
        request.size.width,
        &cfg,
        layer.compact_override,
    );
    let (rows, selected) = processes::rows(layer, &snapshot, &request.state, &cfg);
    let mut children = Vec::new();
    children.push(child(
        Size::Fixed(plan.summary_height),
        Some(plan.summary_height.min(3)),
        overview::node(&snapshot, &layer.history, &theme, &cfg),
    ));
    children.push(child(
        Size::Fixed(plan.interfaces_height),
        Some(3),
        interfaces::node(
            &snapshot,
            &layer.history,
            &theme,
            &cfg,
            plan.compact,
            request.size.width,
        ),
    ));
    children.push(child(
        if plan.show_details {
            Size::Fixed(plan.processes_height)
        } else {
            Size::Fill
        },
        Some(3),
        processes::node(&rows, selected, &theme, plan.compact, request.size.width),
    ));
    if plan.show_details {
        children.push(child(
            Size::Fill,
            None,
            details::node(&snapshot, &theme, &cfg),
        ));
    }
    let scene = Scene::new(SceneNode::Split(SplitNode {
        direction: SplitDirection::Vertical,
        children,
    }));
    let mut response = LayerResponse::scene(id, scene);
    response.state = Some(layer.state());
    response
}

fn child(size: Size, min: Option<u16>, node: SceneNode) -> SplitChild {
    SplitChild {
        size,
        min,
        max: None,
        node,
    }
}
