use serde_json::json;

use crate::{handle, NetLayer};

use super::render_request;
use super::snapshot::sample_snapshot;

#[test]
fn history_tracks_packet_rates_between_ticks() {
    let mut layer = NetLayer::new();
    let mut first = render_request(sample_snapshot(100), 100, 30, json!({}));
    first.tick = 1;
    first.unix_time = 100;
    handle(&mut layer, first);
    assert_eq!(layer.history.last_rx_packet_rate, 0.0);
    let mut second = render_request(sample_snapshot(140), 100, 30, json!({}));
    second.tick = 2;
    second.unix_time = 101;
    handle(&mut layer, second);
    assert!((layer.history.last_rx_packet_rate - 40.0).abs() < 0.01);
    assert!((layer.history.last_tx_packet_rate - 20.0).abs() < 0.01);
    assert_eq!(layer.history.rx_values().len(), 2);
}
