//! Net layer configuration parsed from the kernel `config.json` value.

mod parse;

pub(crate) use parse::parse;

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
    pub weak_wifi_dbm: i32,
    pub saturation_pct: u16,
    pub error_pct: f64,
    pub sample_interval_ms: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            compact: false,
            interfaces: 16,
            processes: 8,
            history: 60,
            summary_height: 8,
            interfaces_height: 7,
            processes_height: 9,
            show_routes: true,
            show_dns: true,
            show_errors: true,
            weak_wifi_dbm: -70,
            saturation_pct: 80,
            error_pct: 1.0,
            sample_interval_ms: 2_000,
        }
    }
}
