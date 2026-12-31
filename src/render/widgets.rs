//! Shared scene-node helpers for the net layer sections.

use xtop_addon_api::widget::{Align, Border};
use xtop_layer_api::scene::{
    PanelNode, SceneNode, SceneStyle, Size, TableCell, TableColumn, TextNode,
};

pub(crate) fn col(title: &str, width: Option<Size>, align: Align) -> TableColumn {
    TableColumn {
        title: title.to_string(),
        width,
        align,
    }
}

pub(crate) fn cell(text: &str, style: Option<SceneStyle>) -> TableCell {
    TableCell {
        text: text.to_string(),
        style,
    }
}

pub(crate) fn panel(title: String, content: SceneNode) -> SceneNode {
    SceneNode::Panel(PanelNode {
        title: Some(title),
        border: Some(Border::Rounded),
        style: None,
        content: Box::new(content),
    })
}

pub(crate) fn empty_text(message: &str) -> SceneNode {
    SceneNode::Text(TextNode::plain(message))
}

pub(crate) fn fg(role: xtop_layer_api::scene::ThemeColor) -> Option<SceneStyle> {
    Some(SceneStyle {
        fg: Some(role),
        ..Default::default()
    })
}
