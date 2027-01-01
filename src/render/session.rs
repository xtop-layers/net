use xtop_addon_api::model::SystemSnapshot;
use xtop_layer_api::LayerState;

use crate::app::{Focus, NetLayer};

use super::config::Config;

pub(crate) fn sync_selection(
    layer: &mut NetLayer,
    snapshot: &SystemSnapshot,
    state: &LayerState,
    cfg: &Config,
) {
    layer.last_ifaces = snapshot
        .networks
        .iter()
        .take(cfg.interfaces)
        .map(|net| net.name.clone())
        .collect();
    if layer.last_ifaces.is_empty() {
        layer.selected_iface = 0;
        return;
    }
    layer.selected_iface = layer
        .selected_iface
        .min(layer.last_ifaces.len().saturating_sub(1));
    if layer.focus == Focus::Interfaces {
        if let Some(selection) = state.selection.as_deref() {
            if let Some(index) = layer.last_ifaces.iter().position(|name| name == selection) {
                layer.selected_iface = index;
            }
        }
    }
}
