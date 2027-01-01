//! Text spans for the overview panel.

mod text;

use xtop_layer_api::scene::{SceneStyle, TextSpan, ThemeColor};

use super::super::history::History;
use super::Stats;

pub(super) fn build(stats: &Stats, history: &History, compact: bool) -> Vec<TextSpan> {
    let lines = text::lines(stats, history);
    if compact {
        let tail = if stats.alerts.is_empty() {
            line(&lines.third, ThemeColor::Dim)
        } else {
            line(&lines.fifth, ThemeColor::Indexed(1))
        };
        return vec![
            line(&lines.first, ThemeColor::Foreground),
            line("\n", ThemeColor::Dim),
            tail,
        ];
    }
    let last = if stats.alerts.is_empty() {
        line(&lines.fifth, ThemeColor::Dim)
    } else {
        line(&lines.fifth, ThemeColor::Indexed(1))
    };
    vec![
        line(&lines.first, ThemeColor::Foreground),
        line("\n", ThemeColor::Dim),
        line(&lines.second, ThemeColor::Foreground),
        line("\n", ThemeColor::Dim),
        line(&lines.third, ThemeColor::Dim),
        line("\n", ThemeColor::Dim),
        line(&lines.sixth, ThemeColor::Dim),
        line("\n", ThemeColor::Dim),
        line(&lines.fourth, ThemeColor::Dim),
        line("\n", ThemeColor::Dim),
        last,
    ]
}

fn line(text: &str, color: ThemeColor) -> TextSpan {
    TextSpan {
        text: text.to_string(),
        style: Some(SceneStyle {
            fg: Some(color),
            ..Default::default()
        }),
    }
}
