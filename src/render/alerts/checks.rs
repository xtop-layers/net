use xtop_addon_api::model::SystemSnapshot;

use super::super::config::Config;
use super::super::format;
use super::super::history::History;
use super::rates;
use super::wireless::weak_wifi;

pub(crate) fn collect(snapshot: &SystemSnapshot, history: &History, cfg: &Config) -> Vec<String> {
    let mut alerts = Vec::new();
    for detail in &snapshot.details.networks {
        if detail.name == "lo" {
            continue;
        }
        let state = detail.operational_state.to_ascii_lowercase();
        let down = detail.carrier == Some(false)
            || matches!(state.as_str(), "down" | "lowerlayerdown" | "notpresent");
        if down {
            alerts.push(format!("{}: no carrier", detail.name));
        }
    }
    let default_present = snapshot
        .details
        .routes
        .iter()
        .any(|route| format::is_default_route(&route.destination, route.prefix_length));
    if !snapshot.details.routes.is_empty() && !default_present {
        alerts.push("no default route".to_string());
    }
    if snapshot.details.dns_servers.is_empty() {
        alerts.push("no DNS servers".to_string());
    }
    for detail in &snapshot.details.networks {
        if let Some(value) = weak_wifi(detail, cfg) {
            alerts.push(format!("{}: weak Wi-Fi ({value})", detail.name));
        }
    }
    rates::push(snapshot, history, cfg, &mut alerts);
    alerts
}
