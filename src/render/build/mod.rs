//! Scene builders for the dashboard and sockets views.

mod bottom;
mod dashboard;
mod sockets;

pub(crate) use dashboard::dashboard;
pub(crate) use sockets::sockets;

use xtop_layer_api::scene::{SceneNode, Size, SplitChild};

pub(super) fn child(size: Size, min: Option<u16>, node: SceneNode) -> SplitChild {
    SplitChild {
        size,
        min,
        max: None,
        node,
    }
}
