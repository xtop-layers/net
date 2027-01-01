use xtop_layer_api::scene::ThemeColor;

use crate::extra::ExtraData;

use super::Line;

pub(super) fn push(lines: &mut Vec<Line>, extra: &ExtraData) {
    for row in extra.connections() {
        if lines.len() >= 6 {
            return;
        }
        if !row.state.eq_ignore_ascii_case("listen") {
            continue;
        }
        let uid = row
            .uid
            .map(|uid| uid.to_string())
            .unwrap_or_else(|| "-".to_string());
        lines.push(Line {
            text: format!("listen {} {} uid {uid}", row.protocol, row.local),
            color: ThemeColor::Foreground,
        });
    }
    if lines.len() < 6 {
        if let Some(error) = extra.error() {
            lines.push(Line {
                text: format!("listeners: {error}"),
                color: ThemeColor::Indexed(1),
            });
        } else if extra.connection_count() == 0 {
            lines.push(Line {
                text: "listeners: none sampled".to_string(),
                color: ThemeColor::Dim,
            });
        }
    }
}
