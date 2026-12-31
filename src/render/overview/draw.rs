//! `Draw` escape ops for the overview sparklines.

use xtop_addon_api::widget::{Align, Op, Rect, Span};
use xtop_layer_api::scene::DrawNode;
use xtop_layer_api::LayerTheme;

use super::super::history::History;

pub(super) fn build(history: &History, theme: &LayerTheme) -> DrawNode {
    let rx_color = theme.palette[2];
    let tx_color = theme.palette[4];
    DrawNode {
        version: 1,
        ops: vec![
            Op::Sparkline {
                rect: Rect::new(0, 0, 200, 2),
                data: history.rx_values(),
                fg: Some(rx_color),
                bg: None,
            },
            Op::Sparkline {
                rect: Rect::new(0, 2, 200, 2),
                data: history.tx_values(),
                fg: Some(tx_color),
                bg: None,
            },
            Op::Text {
                rect: Rect::new(0, 0, 5, 1),
                spans: vec![Span::new("RX")],
                align: Align::Left,
                wrap: false,
            },
            Op::Text {
                rect: Rect::new(0, 2, 5, 1),
                spans: vec![Span::new("TX")],
                align: Align::Left,
                wrap: false,
            },
        ],
    }
}
