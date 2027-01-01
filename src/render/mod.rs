//! Scene renderer for the net layer.

pub(crate) mod alerts;
mod build;
pub(crate) mod config;
pub(crate) mod details;
pub(crate) mod format;
pub(crate) mod history;
mod iface_detail;
pub(crate) mod interfaces;
mod layout;
pub(crate) mod overview;
pub(crate) mod process_list;
pub(crate) mod processes;
mod session;
mod sockets;
mod widgets;
mod wifi;

use xtop_addon_api::model::SystemSnapshot;
use xtop_layer_api::scene::Scene;
use xtop_layer_api::{LayerRequest, LayerResponse, LayerTheme};

use crate::app::{NetLayer, View};

/// Render one scene response for a render request.
pub(crate) fn handle(layer: &mut NetLayer, request: &LayerRequest) -> LayerResponse {
    let id = request.id;
    let cfg = config::parse(&request.config);
    let default_snapshot = SystemSnapshot::default();
    let snapshot = request.snapshot.as_ref().unwrap_or(&default_snapshot);
    let default_theme = LayerTheme::default();
    let theme = request.theme.as_ref().unwrap_or(&default_theme);
    layer.history.update(
        &snapshot.networks,
        request.tick,
        request.unix_time,
        cfg.history,
    );
    layer.extra.refresh_if_stale(cfg.sample_interval_ms);
    session::sync_selection(layer, snapshot, &request.state, &cfg);
    let (rows, selected) =
        process_list::rows(layer, snapshot, &request.state, &cfg, request.unix_time);
    let counts = layout::Counts {
        interfaces: snapshot.networks.len(),
        processes: rows.len(),
    };
    let plan = layout::plan(
        request.size.height,
        request.size.width,
        &cfg,
        layer.compact_override,
        counts,
    );
    let scene: Scene = match layer.view {
        View::Dashboard => build::dashboard(
            layer,
            snapshot,
            theme,
            &cfg,
            &plan,
            &rows,
            selected,
            request.size.width,
        ),
        View::Sockets => build::sockets(layer, snapshot, theme, &cfg, &plan),
    };
    let mut response = LayerResponse::scene(id, scene);
    response.state = Some(layer.state());
    response
}
