//! Routes and DNS/resolver section for the full layout.

mod dns;
pub(crate) mod resolv;
mod routes;

use xtop_addon_api::model::SystemSnapshot;
use xtop_layer_api::scene::{SceneNode, Size, SplitChild, SplitDirection, SplitNode};
use xtop_layer_api::LayerTheme;

use super::config::Config;

pub(crate) fn node(snapshot: &SystemSnapshot, _theme: &LayerTheme, cfg: &Config) -> SceneNode {
    let mut children = Vec::new();
    if cfg.show_routes {
        children.push(SplitChild {
            size: if cfg.show_dns {
                Size::Percent(60)
            } else {
                Size::Fill
            },
            min: Some(20),
            max: None,
            node: routes::node(snapshot),
        });
    }
    if cfg.show_dns {
        children.push(SplitChild {
            size: Size::Fill,
            min: Some(16),
            max: None,
            node: dns::node(snapshot),
        });
    }
    SceneNode::Split(SplitNode {
        direction: SplitDirection::Horizontal,
        children,
    })
}
