//! Interactive actions sent as `command` operations.

use xtop_layer_api::{LayerRequest, LayerResponse};

use crate::render::config;

use super::NetLayer;

const ACTION_IDS: [&str; 5] = [
    "refresh",
    "toggle_compact",
    "select_next",
    "select_prev",
    "cycle_sort",
];

pub(crate) fn is_action(command: &str) -> bool {
    ACTION_IDS.contains(&command)
}

pub(crate) fn handle(layer: &mut NetLayer, request: &LayerRequest) -> LayerResponse {
    let id = request.id;
    match request.command.as_str() {
        "refresh" => {
            layer.history.clear();
            LayerResponse::ok(id)
        }
        "toggle_compact" => {
            let cfg = config::parse(&request.config);
            let current = layer.compact_override.unwrap_or(cfg.compact);
            layer.compact_override = Some(!current);
            LayerResponse::ok(id)
        }
        "select_next" => {
            if !layer.last_pids.is_empty() {
                layer.selected = (layer.selected + 1) % layer.last_pids.len();
            }
            LayerResponse::ok(id).with_state(layer.state())
        }
        "select_prev" => {
            if !layer.last_pids.is_empty() {
                let len = layer.last_pids.len();
                layer.selected = (layer.selected + len - 1) % len;
            }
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
