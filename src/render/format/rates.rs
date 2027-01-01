//! Rate and packet-per-second formatting.

use super::units::{bytes, count};

pub(crate) fn rate(value: f64) -> String {
    if !value.is_finite() || value <= 0.0 {
        return "0 B/s".to_string();
    }
    format!("{}/s", bytes(value.round() as u64))
}

pub(crate) fn rate_short(value: f64) -> String {
    const UNITS: [&str; 5] = ["B", "K", "M", "G", "T"];
    if !value.is_finite() || value <= 0.0 {
        return "0/s".to_string();
    }
    let mut size = value;
    let mut unit = 0usize;
    while size >= 1024.0 && unit + 1 < UNITS.len() {
        size /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{value:.0}B/s")
    } else {
        format!("{size:.1}{}/s", UNITS[unit])
    }
}

pub(crate) fn pps(value: f64) -> String {
    if !value.is_finite() || value <= 0.0 {
        return "0 p/s".to_string();
    }
    format!("{}/s", count(value.round() as u64))
}
