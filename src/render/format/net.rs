//! Network-specific derived formatting (utilization, Wi-Fi, sparklines).

pub(crate) fn link_utilization(rate_bytes: f64, link_bps: Option<u64>) -> Option<f64> {
    let link = link_bps? as f64;
    if link <= 0.0 {
        return None;
    }
    if !rate_bytes.is_finite() || rate_bytes <= 0.0 {
        return Some(0.0);
    }
    Some(rate_bytes.max(0.0) * 8.0 * 100.0 / link)
}

pub(crate) fn signal_percent(signal_dbm: Option<i32>, quality: Option<u8>) -> Option<f64> {
    if let Some(quality) = quality {
        return Some(f64::from(quality.min(100)));
    }
    let dbm = signal_dbm?;
    let percent = match dbm {
        d if d >= -50 => 100.0,
        d if d >= -60 => 80.0,
        d if d >= -70 => 60.0,
        d if d >= -80 => 40.0,
        d if d >= -90 => 20.0,
        _ => 10.0,
    };
    Some(percent)
}

pub(crate) fn signal_bar(percent: f64) -> String {
    let filled = ((percent.clamp(0.0, 100.0) / 100.0) * 8.0).round() as usize;
    format!("{}{}", "█".repeat(filled), "░".repeat(8 - filled))
}

pub(crate) fn wifi_channel(frequency_mhz: u32) -> String {
    let (channel, band) = match frequency_mhz {
        2_412..=2_472 => (((frequency_mhz - 2_407) / 5), "2.4 GHz"),
        2_484 => (14, "2.4 GHz"),
        5_000..=5_900 => ((frequency_mhz - 5_000) / 5, "5 GHz"),
        5_955..=7_115 => ((frequency_mhz - 5_950) / 5, "6 GHz"),
        _ => return format!("{frequency_mhz} MHz"),
    };
    format!("{frequency_mhz} MHz ch{channel} {band}")
}

pub(crate) fn mini_sparkline(values: &[f64], width: usize) -> String {
    const BARS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    if values.is_empty() || width == 0 {
        return "-".to_string();
    }
    let start = values.len().saturating_sub(width);
    let slice = &values[start..];
    let max = slice
        .iter()
        .copied()
        .filter(|value| value.is_finite())
        .fold(0.0_f64, f64::max);
    if max <= 0.0 {
        return "▁".repeat(slice.len());
    }
    slice
        .iter()
        .map(|value| {
            let index = if value.is_finite() && *value > 0.0 {
                ((*value / max) * 7.0).round() as usize
            } else {
                0
            };
            BARS[index.min(7)]
        })
        .collect()
}
