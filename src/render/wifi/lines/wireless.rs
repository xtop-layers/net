use xtop_addon_api::model::NetworkDetails;
use xtop_layer_api::scene::ThemeColor;

use super::super::super::alerts::weak_wifi;
use super::super::super::config::Config;
use super::super::super::format;
use super::Line;

pub(super) fn push(lines: &mut Vec<Line>, detail: &NetworkDetails, cfg: &Config) {
    let Some(wireless) = &detail.wireless else {
        lines.push(Line {
            text: link_line(detail),
            color: ThemeColor::Dim,
        });
        return;
    };
    let weak = weak_wifi(detail, cfg);
    let color = if weak.is_some() {
        ThemeColor::Indexed(1)
    } else {
        ThemeColor::Foreground
    };
    let ssid = wireless.ssid.as_deref().unwrap_or("?");
    let mut head = format!("{}  wifi {ssid}", detail.name);
    if weak.is_some() {
        head.push_str(&format!("  WEAK (<{} dBm)", cfg.weak_wifi_dbm));
    }
    let signal = wireless.signal_dbm;
    let quality = wireless.link_quality;
    let percent = format::signal_percent(signal, quality).unwrap_or(0.0);
    let dbm = signal
        .map(|value| format!("{value} dBm"))
        .unwrap_or_else(|| "-".to_string());
    let qual = quality
        .map(|value| format!("q{value}%"))
        .unwrap_or_else(|| "-".to_string());
    let channel = wireless
        .frequency_mhz
        .map(format::wifi_channel)
        .unwrap_or_else(|| "-".to_string());
    lines.push(Line { text: head, color });
    if lines.len() < 6 {
        lines.push(Line {
            text: format!(
                "  {} {} {} {channel}",
                format::signal_bar(percent),
                dbm,
                qual
            ),
            color,
        });
    }
}

fn link_line(detail: &NetworkDetails) -> String {
    let carrier = match detail.carrier {
        Some(true) => "up",
        Some(false) => "down",
        None => "-",
    };
    let mac = if detail.mac.is_empty() {
        "-"
    } else {
        detail.mac.as_str()
    };
    let changes = detail
        .carrier_changes
        .map(|value| value.to_string())
        .unwrap_or_else(|| "-".to_string());
    format!(
        "{} carrier {carrier} mac {mac} changes {changes}",
        detail.name
    )
}
