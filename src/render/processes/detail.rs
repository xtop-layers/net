use xtop_addon_api::widget::Align;
use xtop_layer_api::scene::{SceneNode, SceneStyle, TextNode, TextSpan, ThemeColor};

use super::super::format;
use super::ProcessRow;

pub(super) fn node(row: &ProcessRow) -> SceneNode {
    let first = format!(
        "PID {} · user {} · rx {} · tx {} · total {} · share {:.1}%",
        row.pid,
        row.user,
        format::rate(row.rx_rate),
        format::rate(row.tx_rate),
        format::bytes(row.total),
        row.share
    );
    let second = format!("cmd: {}", row.cmd);
    SceneNode::Text(TextNode {
        spans: vec![
            TextSpan {
                text: first,
                style: Some(SceneStyle {
                    fg: Some(ThemeColor::Foreground),
                    ..Default::default()
                }),
            },
            TextSpan {
                text: format!("\n{second}"),
                style: Some(SceneStyle::fg(ThemeColor::Dim)),
            },
        ],
        style: None,
        align: Align::Left,
        wrap: true,
    })
}
