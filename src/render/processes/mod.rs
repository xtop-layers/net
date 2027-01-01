//! Network processes panel with rates, share and selected-process detail.

mod detail;
mod table;

use xtop_layer_api::scene::{SceneNode, Size, SplitChild, SplitDirection, SplitNode};
use xtop_layer_api::LayerTheme;

use super::widgets::{empty_text, panel};

#[derive(Clone, Debug)]
pub(crate) struct ProcessRow {
    pub pid: u32,
    pub name: String,
    pub user: String,
    pub cmd: String,
    pub rx: u64,
    pub tx: u64,
    pub total: u64,
    pub rx_rate: f64,
    pub tx_rate: f64,
    pub rate: f64,
    pub share: f64,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn node(
    rows: &[ProcessRow],
    selected: Option<usize>,
    _theme: &LayerTheme,
    compact: bool,
    width: u16,
    visible_rows: usize,
) -> SceneNode {
    if rows.is_empty() {
        return panel(
            "Network processes (0)".to_string(),
            empty_text("No per-process TCP network data in this sample"),
        );
    }
    let selected_index = selected.filter(|index| *index < rows.len());
    let rows_count = visible_rows.max(1).min(rows.len());
    let start = window_start(rows.len(), rows_count, selected_index.unwrap_or(0));
    let visible = &rows[start..start + rows_count];
    let local = selected_index.map(|index| index.saturating_sub(start));
    let table = table::build(visible, local, compact, width);
    let content = if compact {
        table
    } else if let Some(row) = selected_index.and_then(|index| rows.get(index)) {
        SceneNode::Split(SplitNode {
            direction: SplitDirection::Vertical,
            children: vec![
                SplitChild {
                    size: Size::Fill,
                    min: Some(1),
                    max: None,
                    node: table,
                },
                SplitChild {
                    size: Size::Fixed(2),
                    min: Some(1),
                    max: None,
                    node: detail::node(row),
                },
            ],
        })
    } else {
        table
    };
    panel(format!("Network processes ({})", rows.len()), content)
}

fn window_start(total: usize, visible: usize, selected: usize) -> usize {
    if total <= visible {
        return 0;
    }
    selected
        .saturating_sub(visible / 2)
        .min(total.saturating_sub(visible))
}
