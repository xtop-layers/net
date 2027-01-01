//! `Draw` escape ops for overview RX/TX, error/drop and packet sparklines.

use xtop_addon_api::widget::{Align, Op, Rect, Span};
use xtop_layer_api::scene::DrawNode;
use xtop_layer_api::LayerTheme;

use super::super::format;
use super::super::history::History;

pub(super) fn build(history: &History, theme: &LayerTheme, compact: bool) -> DrawNode {
    let rx = sanitize(history.rx_values());
    let tx = sanitize(history.tx_values());
    if compact {
        return DrawNode {
            version: 1,
            ops: vec![
                Op::Sparkline {
                    rect: Rect::new(0, 0, 200, 1),
                    data: rx,
                    fg: Some(theme.palette[2]),
                    bg: None,
                },
                Op::Sparkline {
                    rect: Rect::new(0, 1, 200, 1),
                    data: tx,
                    fg: Some(theme.palette[4]),
                    bg: None,
                },
                Op::Text {
                    rect: Rect::new(0, 0, 5, 1),
                    spans: vec![Span::new("RX")],
                    align: Align::Left,
                    wrap: false,
                },
                Op::Text {
                    rect: Rect::new(0, 1, 5, 1),
                    spans: vec![Span::new("TX")],
                    align: Align::Left,
                    wrap: false,
                },
            ],
        };
    }
    let errors = sanitize(history.error_drop_values());
    let packets = sanitize(history.packet_values());
    let rx_value = format::rate(peak(&rx));
    let tx_value = format::rate(peak(&tx));
    let error_value = format::rate(peak(&errors));
    let packet_value = format::pps(peak(&packets));
    let entries = [
        ("RX", rx, theme.palette[2], rx_value, 0u16, 2u16),
        ("TX", tx, theme.palette[4], tx_value, 2, 1),
        ("ER", errors, theme.palette[1], error_value, 3, 1),
        ("PK", packets, theme.palette[6], packet_value, 4, 1),
    ];
    let mut ops = Vec::new();
    for (label, data, color, value, y, height) in entries {
        ops.push(Op::Sparkline {
            rect: Rect::new(20, y, 180, height),
            data,
            fg: Some(color),
            bg: None,
        });
        ops.push(Op::Text {
            rect: Rect::new(0, y, 20, 1),
            spans: vec![Span::new(format!("{label} {value}"))],
            align: Align::Left,
            wrap: false,
        });
    }
    DrawNode { version: 1, ops }
}

fn sanitize(values: Vec<f64>) -> Vec<f64> {
    values
        .into_iter()
        .map(|value| {
            if value.is_finite() && value > 0.0 {
                value
            } else {
                0.0
            }
        })
        .collect()
}

fn peak(values: &[f64]) -> f64 {
    values.iter().copied().fold(0.0_f64, f64::max)
}
