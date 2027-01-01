//! Interactive actions sent as `command` operations.

mod select;

use xtop_layer_api::{LayerRequest, LayerResponse};

use crate::render::config;

use super::NetLayer;

const ACTION_IDS: [&str; 9] = [
    "refresh",
    "toggle_compact",
    "toggle_view",
    "toggle_focus",
    "select_next",
    "select_prev",
    "select_iface_next",
    "select_iface_prev",
    "cycle_sort",
];

pub(crate) fn is_action(command: &str) -> bool {
    ACTION_IDS.contains(&command)
}

pub(crate) fn handle(layer: &mut NetLayer, request: &LayerRequest) -> LayerResponse {
    let id = request.id;
    match request.command.as_str() {
        "refresh" => {
            layer.reset_rates();
            LayerResponse::ok(id)
        }
        "toggle_compact" => {
            let cfg = config::parse(&request.config);
            let current = layer.compact_override.unwrap_or(cfg.compact);
            layer.compact_override = Some(!current);
            LayerResponse::ok(id)
        }
        "toggle_view" => {
            layer.view = layer.view.next();
            LayerResponse::ok(id).with_state(layer.state())
        }
        "toggle_focus" => {
            layer.focus = layer.focus.next();
            LayerResponse::ok(id).with_state(layer.state())
        }
        "select_next" => {
            select::focused(layer, true);
            LayerResponse::ok(id).with_state(layer.state())
        }
        "select_prev" => {
            select::focused(layer, false);
            LayerResponse::ok(id).with_state(layer.state())
        }
        "select_iface_next" => {
            select::interfaces(layer, true);
            LayerResponse::ok(id).with_state(layer.state())
        }
        "select_iface_prev" => {
            select::interfaces(layer, false);
            LayerResponse::ok(id).with_state(layer.state())
        }
        "cycle_sort" => {
            layer.sort = layer.sort.next();
            layer.selected = 0;
            LayerResponse::ok(id).with_state(layer.state())
        }
        _ => LayerResponse::error(id, "unknown action"),
    }
}
