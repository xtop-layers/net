use serde_json::json;

use crate::{handle, NetLayer};

use super::snapshot::sample_snapshot;
use super::{render_request, scene_json};

#[test]
fn full_scene_contains_all_sections_and_draw_ops() {
    let mut layer = NetLayer::new();
    let response = handle(
        &mut layer,
        render_request(sample_snapshot(100), 130, 40, json!({})),
    );
    assert!(response.error.is_none());
    let (scene, json) = scene_json(response.clone());
    assert_eq!(scene.version, 1);
    scene.validate(512, 512).unwrap();
    for needle in [
        "Network overview",
        "Interfaces",
        "Interface detail · eth0",
        "Wi-Fi",
        "Network processes",
        "Routes",
        "DNS and links",
        "sparkline",
        "eth0",
        "wlan0",
        "wifi LabNet",
        "5200 MHz ch40 5 GHz",
        "curl",
        "cmd: curl https://example.test",
        "1.1.1.1(dup)",
        "v6: 2001:4860:4860::8888",
        "192.168.1.1(priv)",
        "Search:",
        "Options:",
        "Resolver:",
        "Default: via 192.168.1.1 dev eth0 metric 100",
        "IPv4 2 · IPv6 1",
        "UG",
    ] {
        assert!(json.contains(needle), "missing {needle}");
    }
    assert!(response
        .state
        .as_ref()
        .and_then(|state| state.sort.as_ref())
        .is_some());
}

#[test]
fn compact_layout_is_responsive_and_hides_details() {
    let mut layer = NetLayer::new();
    let response = handle(
        &mut layer,
        render_request(sample_snapshot(100), 60, 14, json!({"compact": false})),
    );
    let (_, json) = scene_json(response);
    assert!(json.contains("Network overview"));
    assert!(json.contains("Interfaces"));
    assert!(json.contains("Network processes"));
    assert!(!json.contains("Routes"));
    assert!(!json.contains("DNS and links"));
    assert!(!json.contains("Interface detail"));
    assert!(!json.contains("Wi-Fi"));
}
