use xtop_addon_api::model::SystemSnapshot;
use xtop_addon_api::widget::Align;
use xtop_layer_api::scene::{SceneNode, TextNode, TextSpan};

use super::super::widgets::panel;

pub(super) fn node(snapshot: &SystemSnapshot) -> SceneNode {
    let mut spans = Vec::new();
    if snapshot.details.dns_servers.is_empty() {
        spans.push(TextSpan {
            text: "DNS: none".to_string(),
            style: None,
        });
    } else {
        spans.push(TextSpan {
            text: format!("DNS: {}", snapshot.details.dns_servers.join(", ")),
            style: None,
        });
    }
    for detail in snapshot.details.networks.iter().take(4) {
        if let Some(wireless) = &detail.wireless {
            let mut line = format!(
                "\n{}: wifi {}",
                detail.name,
                wireless.ssid.as_deref().unwrap_or("?")
            );
            if let Some(signal) = wireless.signal_dbm {
                line.push_str(&format!(" {signal}dBm"));
            }
            if let Some(quality) = wireless.link_quality {
                line.push_str(&format!(" q{quality}%"));
            }
            if let Some(frequency) = wireless.frequency_mhz {
                line.push_str(&format!(" {frequency}MHz"));
            }
            spans.push(TextSpan {
                text: line,
                style: None,
            });
        } else if detail.carrier.is_some() || detail.carrier_changes.is_some() {
            let carrier = match detail.carrier {
                Some(true) => "up",
                Some(false) => "down",
                None => "?",
            };
            let mut line = format!("\n{}: carrier {carrier} mac {}", detail.name, detail.mac);
            if let Some(changes) = detail.carrier_changes {
                line.push_str(&format!(" changes {changes}"));
            }
            spans.push(TextSpan {
                text: line,
                style: None,
            });
        }
    }
    panel(
        "DNS and links".to_string(),
        SceneNode::Text(TextNode {
            spans,
            style: None,
            align: Align::Left,
            wrap: true,
        }),
    )
}
