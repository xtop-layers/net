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

pub(crate) fn node(
    snapshot: &SystemSnapshot,
    history: &History,
    _theme: &LayerTheme,
    cfg: &Config,
    compact: bool,
    width: u16,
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
    let wide = !compact && width >= 112;
    let medium = !compact && width >= 84;
    let (columns, rows) = if wide {
        wide::build(&networks, &details, history, cfg)
    } else {
        compact::build(&networks, &details, history, cfg, medium)
    };
    widgets::panel(
        title,
        SceneNode::Table(TableNode {
            columns,
            rows,
            selected: None,
            style: None,
        }),
    )
}
