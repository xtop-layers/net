use serde_json::Value;

use super::Config;

pub(crate) fn parse(value: &Value) -> Config {
    let mut config = Config::default();
    let Some(map) = value.as_object() else {
        return config;
    };
    if let Some(value) = map.get("compact").and_then(Value::as_bool) {
        config.compact = value;
    }
    if let Some(value) = map.get("interfaces").and_then(Value::as_u64) {
        config.interfaces = (value as usize).clamp(1, 16);
    }
    if let Some(value) = map.get("processes").and_then(Value::as_u64) {
        config.processes = (value as usize).clamp(1, 32);
    }
    if let Some(value) = map.get("history").and_then(Value::as_u64) {
        config.history = (value as usize).clamp(2, 300);
    }
    if let Some(value) = map.get("summary_height").and_then(Value::as_u64) {
        config.summary_height = (value as u16).clamp(4, 12);
    }
    if let Some(value) = map.get("interfaces_height").and_then(Value::as_u64) {
        config.interfaces_height = (value as u16).clamp(3, 24);
    }
    if let Some(value) = map.get("processes_height").and_then(Value::as_u64) {
        config.processes_height = (value as u16).clamp(3, 24);
    }
    for (key, field) in [
        ("show_routes", &mut config.show_routes),
        ("show_dns", &mut config.show_dns),
        ("show_errors", &mut config.show_errors),
    ] {
        if let Some(value) = map.get(key).and_then(Value::as_bool) {
            *field = value;
        }
    }
    if let Some(value) = map.get("weak_wifi_dbm").and_then(Value::as_i64) {
        config.weak_wifi_dbm = value.clamp(-120, 0) as i32;
    }
    if let Some(value) = map.get("saturation_pct").and_then(Value::as_u64) {
        config.saturation_pct = value.clamp(1, 100) as u16;
    }
    if let Some(value) = map.get("error_pct").and_then(Value::as_f64) {
        config.error_pct = value.clamp(0.0, 100.0);
    }
    if let Some(value) = map.get("sample_interval_ms").and_then(Value::as_u64) {
        config.sample_interval_ms = value.min(60_000);
    }
    config
}
