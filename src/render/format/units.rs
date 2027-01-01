//! Byte, count and link-speed formatting.

pub(crate) fn bytes(value: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut size = value as f64;
    let mut unit = 0usize;
    while size >= 1024.0 && unit + 1 < UNITS.len() {
        size /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{value} B")
    } else {
        format!("{size:.1} {}", UNITS[unit])
    }
}

pub(crate) fn count(value: u64) -> String {
    if value >= 1_000_000_000 {
        format!("{:.1}G", value as f64 / 1_000_000_000.0)
    } else if value >= 1_000_000 {
        format!("{:.1}M", value as f64 / 1_000_000.0)
    } else if value >= 1_000 {
        format!("{:.1}K", value as f64 / 1_000.0)
    } else {
        value.to_string()
    }
}

pub(crate) fn link_speed(bits: u64) -> String {
    if bits >= 1_000_000_000 {
        format!("{} Gb/s", bits / 1_000_000_000)
    } else if bits >= 1_000_000 {
        format!("{} Mb/s", bits / 1_000_000)
    } else {
        format!("{} b/s", bits)
    }
}

pub(crate) fn pct(value: f64) -> String {
    if !value.is_finite() || value <= 0.0 {
        "0.0%".to_string()
    } else if value >= 100.0 {
        format!("{value:.0}%")
    } else {
        format!("{value:.1}%")
    }
}

pub(crate) fn avg_packet(bytes: u64, packets: u64) -> String {
    if packets == 0 {
        "-".to_string()
    } else {
        format!("{:.0} B", bytes as f64 / packets as f64)
    }
}
