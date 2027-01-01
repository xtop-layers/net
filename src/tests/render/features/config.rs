use serde_json::json;

use crate::render::config;

#[test]
fn config_parses_thresholds_and_clamps_ranges() {
    let cfg = config::parse(&json!({
        "weak_wifi_dbm": -65,
        "saturation_pct": 55,
        "error_pct": 2.5,
        "sample_interval_ms": 0
    }));
    assert_eq!(cfg.weak_wifi_dbm, -65);
    assert_eq!(cfg.saturation_pct, 55);
    assert_eq!(cfg.error_pct, 2.5);
    assert_eq!(cfg.sample_interval_ms, 0);

    let clamped = config::parse(&json!({
        "weak_wifi_dbm": 99,
        "saturation_pct": 500,
        "error_pct": -4.0,
        "sample_interval_ms": 999_999
    }));
    assert_eq!(clamped.weak_wifi_dbm, 0);
    assert_eq!(clamped.saturation_pct, 100);
    assert_eq!(clamped.error_pct, 0.0);
    assert_eq!(clamped.sample_interval_ms, 60_000);
}
