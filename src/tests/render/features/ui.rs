use serde_json::json;

use crate::{handle, NetLayer};

use super::super::snapshot::sample_snapshot;
use super::super::{render_request, scene_json};

#[test]
fn interface_detail_shows_full_counters_and_mini_history() {
    let mut layer = NetLayer::new();
    let response = handle(
        &mut layer,
        render_request(sample_snapshot(100), 130, 40, json!({})),
    );
    let (_, json) = scene_json(response);
    for needle in [
        "carrier up",
        "duplex Full",
        "mtu 1500",
        "speed 1 Gb/s",
        "changes 2",
        "ipv4 192.168.1.10/24",
        "ipv6 fe80::1/64",
        "mac aa:bb:cc:dd:ee:ff",
        "mcast ⇣8 ⇡4",
        "collisions 2",
        "err ⇣1 ⇡2",
        "drop ⇣3 ⇡4",
        "util ⇣0.0% ⇡0.0%",
        "avg pkt ⇣100 B ⇡100 B",
        "hist rx",
        "hist tx",
        "███████░",
    ] {
        assert!(json.contains(needle), "missing {needle}");
    }
}
