//! Text spans for the overview panel.

use xtop_layer_api::scene::{SceneStyle, TextSpan, ThemeColor};

use super::super::format;
use super::super::history::History;
use super::Stats;

pub(super) fn build(stats: &Stats, history: &History) -> Vec<TextSpan> {
    vec![
        span("⇣ ", ThemeColor::Accent),
        span(&format::rate(stats.rx_speed), ThemeColor::Foreground),
        span("   ", ThemeColor::Dim),
        span("⇡ ", ThemeColor::Accent),
        span(&format::rate(stats.tx_speed), ThemeColor::Foreground),
        span("    packets ", ThemeColor::Dim),
        span(
            &format!(
                "⇣ {}/s  ⇡ {}/s",
                format::count(history.last_rx_packet_rate.round() as u64),
                format::count(history.last_tx_packet_rate.round() as u64)
            ),
            ThemeColor::Foreground,
        ),
        span("\n", ThemeColor::Foreground),
        span(
            &format!(
                "total ⇣ {} ({} pkts)   ⇡ {} ({} pkts)",
                format::bytes(stats.rx_total),
                format::count(stats.rx_packets),
                format::bytes(stats.tx_total),
                format::count(stats.tx_packets)
            ),
            ThemeColor::Foreground,
        ),
        span(
            &format!(
                "   errors {}   dropped {}   interfaces {}",
                format::count(stats.errors),
                format::count(stats.dropped),
                stats.active
            ),
            ThemeColor::Dim,
        ),
    ]
}

fn span(text: &str, fg: ThemeColor) -> TextSpan {
    TextSpan {
        text: text.to_string(),
        style: Some(SceneStyle {
            fg: Some(fg),
            ..Default::default()
        }),
    }
}
