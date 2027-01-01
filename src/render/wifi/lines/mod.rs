mod listeners;
mod wireless;

use xtop_addon_api::model::SystemSnapshot;
use xtop_layer_api::scene::ThemeColor;

use crate::extra::ExtraData;

use super::super::config::Config;

pub(super) struct Line {
    pub text: String,
    pub color: ThemeColor,
}

pub(super) fn build(snapshot: &SystemSnapshot, cfg: &Config, extra: &ExtraData) -> Vec<Line> {
    let mut lines = Vec::new();
    for detail in &snapshot.details.networks {
        if lines.len() >= 6 {
            break;
        }
        wireless::push(&mut lines, detail, cfg);
    }
    listeners::push(&mut lines, extra);
    lines
}
