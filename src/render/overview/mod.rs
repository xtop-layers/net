//! Overview panel: aggregate rates, packet rates and Draw sparklines.

mod draw;
mod spans;

use xtop_addon_api::model::SystemSnapshot;
use xtop_addon_api::widget::Align;
use xtop_addon_api::widget::Border;
use xtop_layer_api::scene::{
    PanelNode, SceneNode, Size, SplitChild, SplitDirection, SplitNode, TextNode,
};
use xtop_layer_api::LayerTheme;

use super::config::Config;
use super::history::History;

pub(crate) struct Stats {
    pub rx_speed: f64,
    pub tx_speed: f64,
    pub rx_total: u64,
    pub tx_total: u64,
    pub rx_packets: u64,
    pub tx_packets: u64,
    pub errors: u64,
    pub dropped: u64,
    pub active: usize,
}

pub(crate) fn node(
    snapshot: &SystemSnapshot,
    history: &History,
    theme: &LayerTheme,
    _cfg: &Config,
) -> SceneNode {
    let stats = Stats {
        rx_speed: snapshot.networks.iter().map(|net| net.rx_speed).sum(),
        tx_speed: snapshot.networks.iter().map(|net| net.tx_speed).sum(),
        rx_total: snapshot.networks.iter().map(|net| net.received).sum(),
        tx_total: snapshot.networks.iter().map(|net| net.transmitted).sum(),
        rx_packets: snapshot.networks.iter().map(|net| net.rx_packets).sum(),
        tx_packets: snapshot.networks.iter().map(|net| net.tx_packets).sum(),
        errors: snapshot
            .networks
            .iter()
            .map(|net| net.rx_errors + net.tx_errors)
            .sum(),
        dropped: snapshot
            .networks
            .iter()
            .map(|net| net.rx_dropped + net.tx_dropped)
            .sum(),
        active: snapshot
            .networks
            .iter()
            .filter(|net| net.name != "lo")
            .count(),
    };
    let text = SceneNode::Text(TextNode {
        spans: spans::build(&stats, history),
        style: None,
        align: Align::Left,
        wrap: false,
    });
    let content = SceneNode::Split(SplitNode {
        direction: SplitDirection::Horizontal,
        children: vec![
            SplitChild {
                size: Size::Percent(60),
                min: Some(24),
                max: None,
                node: text,
            },
            SplitChild {
                size: Size::Fill,
                min: Some(10),
                max: None,
                node: SceneNode::Draw(draw::build(history, theme)),
            },
        ],
    });
    SceneNode::Panel(PanelNode {
        title: Some("Network overview".to_string()),
        border: Some(Border::Rounded),
        style: None,
        content: Box::new(content),
    })
}
