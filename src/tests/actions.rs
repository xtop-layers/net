use serde_json::json;
use xtop_layer_api::LayerRequest;

use crate::{handle, NetLayer};

use super::render::{render_request, sample_snapshot};

fn command(layer: &mut NetLayer, name: &str) -> xtop_layer_api::LayerResponse {
    let request = LayerRequest::command("net", name, vec![]).with_id(9);
    handle(layer, request)
}

#[test]
fn selection_and_sort_actions_update_state() {
    let mut layer = NetLayer::new();
    let mut request = render_request(sample_snapshot(100), 100, 30, json!({}));
    request.id = 1;
    handle(&mut layer, request);
    assert_eq!(layer.last_pids, vec![123]);
    assert_eq!(layer.last_ifaces, vec!["eth0", "wlan0"]);

    let next = command(&mut layer, "select_next");
    assert!(next.error.is_none());
    let state = next.state.expect("state");
    assert_eq!(state.focus.as_deref(), Some("interfaces"));
    assert_eq!(state.selection.as_deref(), Some("wlan0"));
    assert_eq!(state.sort.as_ref().unwrap().column, "total");

    let sort = command(&mut layer, "cycle_sort");
    let state = sort.state.expect("state");
    assert_eq!(state.sort.as_ref().unwrap().column, "rx");
    assert_eq!(layer.sort.column(), "rx");
    let sort = command(&mut layer, "cycle_sort");
    assert_eq!(sort.state.unwrap().sort.unwrap().column, "tx");
    let sort = command(&mut layer, "cycle_sort");
    assert_eq!(sort.state.unwrap().sort.unwrap().column, "rate");
    let prev = command(&mut layer, "select_prev");
    assert_eq!(prev.state.unwrap().selection.as_deref(), Some("eth0"));
}

#[test]
fn focus_and_direct_interface_actions_work_without_tab() {
    let mut layer = NetLayer::new();
    let mut request = render_request(sample_snapshot(100), 130, 40, json!({}));
    request.id = 1;
    let response = handle(&mut layer, request);
    let json = serde_json::to_string(&response.scene.unwrap()).unwrap();
    assert!(json.contains("Interface detail · eth0"));

    let direct = command(&mut layer, "select_iface_next");
    let state = direct.state.expect("state");
    assert_eq!(state.focus.as_deref(), Some("interfaces"));
    assert_eq!(state.selection.as_deref(), Some("wlan0"));
    let response = handle(
        &mut layer,
        render_request(sample_snapshot(100), 130, 40, json!({})),
    );
    let json = serde_json::to_string(&response.scene.unwrap()).unwrap();
    assert!(json.contains("Interface detail · wlan0"));

    let focus = command(&mut layer, "toggle_focus").state.expect("state");
    assert_eq!(focus.focus.as_deref(), Some("processes"));
    assert_eq!(focus.selection.as_deref(), Some("123"));
    let next = command(&mut layer, "select_next").state.expect("state");
    assert_eq!(next.selection.as_deref(), Some("123"));

    let prev_iface = command(&mut layer, "select_iface_prev")
        .state
        .expect("state");
    assert_eq!(prev_iface.focus.as_deref(), Some("processes"));
    let back = command(&mut layer, "toggle_focus").state.expect("state");
    assert_eq!(back.focus.as_deref(), Some("interfaces"));
    assert_eq!(back.selection.as_deref(), Some("eth0"));
}

#[test]
fn compact_toggle_and_refresh_actions_work() {
    let mut layer = NetLayer::new();
    let mut request = render_request(sample_snapshot(100), 120, 40, json!({}));
    request.id = 1;
    handle(&mut layer, request);
    assert!(!layer.history.rx_values().is_empty());

    let compact = command(&mut layer, "toggle_compact");
    assert!(compact.error.is_none());
    assert_eq!(layer.compact_override, Some(true));
    let mut request = render_request(sample_snapshot(100), 120, 40, json!({}));
    request.id = 2;
    let response = handle(&mut layer, request);
    let json = serde_json::to_string(&response.scene.unwrap()).unwrap();
    assert!(!json.contains("Routes"));

    let refresh = command(&mut layer, "refresh");
    assert!(refresh.error.is_none());
    assert!(layer.history.rx_values().is_empty());
    assert_eq!(layer.history.last_rx_packet_rate, 0.0);
    assert_eq!(layer.history.peak_rx_speed, 0.0);
    assert!(layer.proc_prev.is_empty());
}
