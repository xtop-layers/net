use crate::render::alerts;
use crate::render::config::Config;
use crate::render::history::History;

use super::super::snapshot::sample_snapshot;

#[test]
fn custom_thresholds_control_wifi_saturation_and_error_alerts() {
    let mut snapshot = sample_snapshot(100);
    snapshot.networks[0].rx_speed = 10_000_000.0;
    snapshot.networks[0].link_speed_bps = Some(1_000_000_000);
    if let Some(wireless) = snapshot.details.networks[1].wireless.as_mut() {
        wireless.signal_dbm = Some(-60);
    }
    let cfg = Config {
        weak_wifi_dbm: -50,
        saturation_pct: 5,
        error_pct: 50.0,
        ..Config::default()
    };
    let history = History::new();
    let found = alerts::collect(&snapshot, &history, &cfg);
    assert!(found
        .iter()
        .any(|alert| alert.contains("wlan0: weak Wi-Fi (-60 dBm)")));
    assert!(found
        .iter()
        .any(|alert| alert.contains("eth0: link saturated")));
    assert!(!found.iter().any(|alert| alert.contains("errors/drops")));

    let quiet = Config {
        weak_wifi_dbm: -80,
        saturation_pct: 90,
        error_pct: 50.0,
        ..Config::default()
    };
    let found = alerts::collect(&snapshot, &history, &quiet);
    assert!(!found
        .iter()
        .any(|alert| alert.contains("wlan0: weak Wi-Fi")));
    assert!(!found
        .iter()
        .any(|alert| alert.contains("eth0: link saturated")));
    assert!(!found.iter().any(|alert| alert.contains("errors/drops")));
}
