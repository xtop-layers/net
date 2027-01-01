//! Open connections panel using cached layer-local sinf samples.

mod rows;

use std::collections::BTreeMap;

use xtop_layer_api::scene::{SceneNode, Size, SplitChild, SplitDirection, SplitNode, TableNode};
use xtop_layer_api::LayerTheme;

use crate::extra::ExtraData;

use super::super::widgets::{empty_text, panel};

pub(crate) fn node(extra: &ExtraData, _theme: &LayerTheme) -> SceneNode {
    let data = extra.connections();
    if data.is_empty() {
        let message = extra
            .error()
            .map(|error| format!("Connections unavailable: {error}"))
            .unwrap_or_else(|| {
                "No open connections (or sampling disabled/unavailable)".to_string()
            });
        return panel("Connections (0)".to_string(), empty_text(&message));
    }
    let mut by_state: BTreeMap<&str, usize> = BTreeMap::new();
    for row in data {
        *by_state.entry(row.state.as_str()).or_default() += 1;
    }
    let states = by_state
        .iter()
        .map(|(state, count)| format!("{state} {count}"))
        .collect::<Vec<_>>()
        .join(" · ");
    let summary = SceneNode::Text(xtop_layer_api::scene::TextNode::plain(format!(
        "listen {} · total {} · {}",
        extra.listening_count(),
        data.len(),
        states
    )));
    let table = SceneNode::Table(TableNode {
        columns: rows::columns(),
        rows: rows::rows(data),
        selected: None,
        style: None,
    });
    let content = SceneNode::Split(SplitNode {
        direction: SplitDirection::Vertical,
        children: vec![
            SplitChild {
                size: Size::Fixed(1),
                min: Some(1),
                max: None,
                node: summary,
            },
            SplitChild {
                size: Size::Fill,
                min: Some(1),
                max: None,
                node: table,
            },
        ],
    });
    panel(format!("Connections ({})", data.len()), content)
}
