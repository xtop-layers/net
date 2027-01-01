//! Text spans for the selected-interface detail panel.

mod lines;
mod values;

use xtop_addon_api::model::{NetworkDetails, NetworkInfo};
use xtop_layer_api::scene::{SceneStyle, TextSpan, ThemeColor};

use super::super::history::History;

pub(super) fn spans(
    net: &NetworkInfo,
    detail: Option<&NetworkDetails>,
    history: &History,
) -> Vec<TextSpan> {
    let lines = lines::build(net, detail, history);
    let mut spans = Vec::new();
    for (index, line) in lines.into_iter().enumerate() {
        if index > 0 {
            spans.push(span("\n", ThemeColor::Dim));
        }
        spans.push(span(&line, ThemeColor::Foreground));
    }
    spans
}

fn span(text: &str, color: ThemeColor) -> TextSpan {
    TextSpan {
        text: text.to_string(),
        style: Some(SceneStyle {
            fg: Some(color),
            ..Default::default()
        }),
    }
}
