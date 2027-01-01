//! Selected-interface detail panel with full counters and mini history.

mod text;

use xtop_addon_api::model::SystemSnapshot;
use xtop_addon_api::widget::Align;
use xtop_layer_api::scene::{SceneNode, TextNode};

use super::config::Config;
use super::history::History;
use super::widgets::{empty_text, panel};

pub(crate) fn node(
    snapshot: &SystemSnapshot,
    history: &History,
    cfg: &Config,
    selected: usize,
) -> SceneNode {
    let networks: Vec<_> = snapshot.networks.iter().take(cfg.interfaces).collect();
    let Some(net) = networks.get(selected.min(networks.len().saturating_sub(1))) else {
        return panel(
            "Interface detail".to_string(),
            empty_text("No network interfaces"),
        );
    };
    let detail = snapshot
        .details
        .networks
        .iter()
        .find(|detail| detail.name == net.name);
    let spans = text::spans(net, detail, history);
    panel(
        format!("Interface detail · {}", net.name),
        SceneNode::Text(TextNode {
            spans,
            style: None,
            align: Align::Left,
            wrap: false,
        }),
    )
}
