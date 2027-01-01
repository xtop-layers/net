use serde_json::json;

use crate::{handle, NetLayer};

use super::render_request;
use super::snapshot::sample_snapshot;

#[test]
fn history_tracks_rates_errors_and_per_interface_history() {
    let mut layer = NetLayer::new();
    let mut first = render_request(sample_snapshot(100), 100, 30, json!({}));
    first.tick = 1;
    first.unix_time = 100;
    handle(&mut layer, first);
    assert_eq!(layer.history.last_rx_packet_rate, 0.0);
    assert_eq!(layer.history.last_error_drop_rate(), 0.0);

    let mut snapshot = sample_snapshot(140);
    snapshot.networks[0].rx_errors += 5;
    snapshot.networks[0].tx_dropped += 10;
    let mut second = render_request(snapshot, 100, 30, json!({}));
    second.tick = 2;
    second.unix_time = 101;
    handle(&mut layer, second);
    assert!((layer.history.last_rx_packet_rate - 40.0).abs() < 0.01);
    assert!((layer.history.last_tx_packet_rate - 20.0).abs() < 0.01);
    assert!((layer.history.last_error_drop_rate() - 15.0).abs() < 0.01);
    assert_eq!(layer.history.rx_values().len(), 2);
    assert_eq!(layer.history.error_drop_values().len(), 2);
    let rates = layer.history.rates("eth0").expect("eth0 rates");
    assert!((rates.rx_errors - 5.0).abs() < 0.01);
    assert!((rates.tx_dropped - 10.0).abs() < 0.01);
    let (rx, tx) = layer.history.iface_values("eth0");
    assert_eq!(rx.len(), 2);
    assert_eq!(tx.len(), 2);
    assert!(layer.history.peak_rx_speed > 0.0);
}
