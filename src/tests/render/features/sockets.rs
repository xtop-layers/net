use serde_json::json;
use xtop_layer_api::LayerRequest;

use crate::{handle, NetLayer};

use super::super::snapshot::sample_snapshot;
use super::super::{render_request, scene_json};

#[test]
fn toggle_view_switches_between_dashboard_and_sockets() {
    let mut layer = NetLayer::new();
    let mut request = render_request(
        sample_snapshot(100),
        130,
        40,
        json!({"sample_interval_ms": 0}),
    );
    request.id = 1;
    let dashboard = handle(&mut layer, request);
    let (_, dashboard) = scene_json(dashboard);
    assert!(dashboard.contains("Interface detail"));
    assert!(dashboard.contains("Connections ("));
    assert!(dashboard.contains("Neighbors ("));

    let command = LayerRequest::command("net", "toggle_view", vec![]).with_id(2);
    let response = handle(&mut layer, command);
    assert!(response.error.is_none());
    let mut request = render_request(
        sample_snapshot(100),
        130,
        40,
        json!({"sample_interval_ms": 0}),
    );
    request.id = 3;
    let sockets = handle(&mut layer, request);
    let (_, sockets) = scene_json(sockets);
    assert!(sockets.contains("Connections ("));
    assert!(sockets.contains("Neighbors ("));
    assert!(sockets.contains("Network overview"));
    assert!(!sockets.contains("Interface detail"));
}
