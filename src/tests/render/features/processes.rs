use serde_json::json;

use crate::{handle, NetLayer};

use super::super::snapshot::sample_snapshot;
use super::super::{render_request, scene_json};

#[test]
fn process_rates_and_detail_update_between_ticks() {
    let mut layer = NetLayer::new();
    let mut first = render_request(sample_snapshot(100), 130, 40, json!({}));
    first.tick = 1;
    first.unix_time = 100;
    handle(&mut layer, first);

    let mut snapshot = sample_snapshot(100);
    snapshot.details.processes[0].network_rx_bytes = Some(8192);
    snapshot.details.processes[0].network_tx_bytes = Some(4096);
    let mut second = render_request(snapshot, 130, 40, json!({}));
    second.tick = 2;
    second.unix_time = 101;
    let response = handle(&mut layer, second);
    let (_, json) = scene_json(response);
    for needle in [
        "rx 4.0 KiB/s",
        "tx 2.0 KiB/s",
        "PID 123 · user 1000",
        "share 100.0%",
        "cmd: curl https://example.test",
    ] {
        assert!(json.contains(needle), "missing {needle}");
    }
}
