//! Interface panel with responsive wide/compact table columns.

mod compact;
mod text;
mod wide;

use std::collections::HashMap;

use xtop_addon_api::model::{NetworkDetails, SystemSnapshot};
use xtop_layer_api::scene::{SceneNode, TableNode};
use xtop_layer_api::LayerTheme;

use super::config::Config;
use super::history::History;
use super::widgets;

#[allow(clippy::too_many_arguments)]
pub(crate) fn node(
    snapshot: &SystemSnapshot,
    history: &History,
    _theme: &LayerTheme,
    cfg: &Config,
    compact: bool,
    width: u16,
    selected: usize,
    visible_rows: usize,
) -> SceneNode {
    let details: HashMap<&str, &NetworkDetails> = snapshot
        .details
        .networks
        .iter()
        .map(|detail| (detail.name.as_str(), detail))
        .collect();
    let networks: Vec<_> = snapshot.networks.iter().take(cfg.interfaces).collect();
    let title = format!(
        "Interfaces ({}/{})",
        networks.len(),
        snapshot.networks.len()
    );
    if networks.is_empty() {
        return widgets::panel(title, widgets::empty_text("No network interfaces"));
    }
    let selected = selected.min(networks.len() - 1);
    let rows = visible_rows.max(1).min(networks.len());
    let start = window_start(networks.len(), rows, selected);
    let window = &networks[start..start + rows];
    let local = selected - start;
    let wide = !compact && width >= 112;
    let medium = !compact && width >= 84;
    let (columns, table_rows) = if wide {
        wide::build(window, &details, history, cfg)
    } else {
        compact::build(window, &details, history, cfg, medium)
    };
    widgets::panel(
        title,
        SceneNode::Table(TableNode {
            columns,
            rows: table_rows,
            selected: Some(local),
            style: None,
        }),
    )
}

fn window_start(total: usize, visible: usize, selected: usize) -> usize {
    if total <= visible {
        return 0;
    }
    selected
        .saturating_sub(visible / 2)
        .min(total.saturating_sub(visible))
}
