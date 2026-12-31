//! Net layer configuration parsed from the kernel `config.json` value.

use serde_json::Value;

#[derive(Clone, Debug)]
pub(crate) struct Config {
    pub compact: bool,
    pub interfaces: usize,
    pub processes: usize,
    pub history: usize,
    pub summary_height: u16,
    pub interfaces_height: u16,
    pub processes_height: u16,
    pub show_routes: bool,
    pub show_dns: bool,
    pub show_errors: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            compact: false,
            interfaces: 4,
            processes: 8,
            history: 60,
            summary_height: 4,
            interfaces_height: 8,
            processes_height: 9,
            show_routes: true,
            show_dns: true,
            show_errors: true,
        }
    }
}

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
        config.summary_height = (value as u16).clamp(3, 12);
    }
    if let Some(value) = map.get("interfaces_height").and_then(Value::as_u64) {
        config.interfaces_height = (value as u16).clamp(3, 24);
    }
    if let Some(value) = map.get("processes_height").and_then(Value::as_u64) {
        config.processes_height = (value as u16).clamp(3, 24);
    }
    if let Some(value) = map.get("show_routes").and_then(Value::as_bool) {
        config.show_routes = value;
    }
    if let Some(value) = map.get("show_dns").and_then(Value::as_bool) {
        config.show_dns = value;
    }
    if let Some(value) = map.get("show_errors").and_then(Value::as_bool) {
        config.show_errors = value;
    }
    config
}
