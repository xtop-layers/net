use std::collections::HashMap;

use xtop_addon_api::model::{NetworkDetails, SystemSnapshot};

use crate::extra::ExtraData;

use super::super::super::alerts;
use super::super::super::config::Config;
use super::super::super::format;
use super::super::super::history::History;
use super::types::Stats;

pub(crate) fn build(
    snapshot: &SystemSnapshot,
    history: &History,
    extra: &ExtraData,
    cfg: &Config,
) -> Stats {
    let details: HashMap<&str, &NetworkDetails> = snapshot
        .details
        .networks
        .iter()
        .map(|detail| (detail.name.as_str(), detail))
        .collect();
    let active = snapshot
        .networks
        .iter()
        .filter(|net| {
            if net.name == "lo" {
                return false;
            }
            details
                .get(net.name.as_str())
                .map(|detail| {
                    let state = detail.operational_state.to_ascii_lowercase();
                    detail.carrier != Some(false)
                        && !matches!(state.as_str(), "down" | "lowerlayerdown" | "notpresent")
                })
                .unwrap_or(true)
        })
        .count();
    let default = snapshot
        .details
        .routes
        .iter()
        .filter(|route| format::is_default_route(&route.destination, route.prefix_length))
        .min_by_key(|route| route.metric.unwrap_or(u32::MAX))
        .map(|route| format!("via {} dev {}", route.gateway, route.interface));
    Stats {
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
        active,
        total: snapshot.networks.len(),
        wireless: details
            .values()
            .filter(|detail| detail.wireless.is_some())
            .count(),
        default,
        connections: extra.connection_count(),
        listening: extra.listening_count(),
        tcp: extra.tcp_count(),
        udp: extra.udp_count(),
        neighbors: extra.neighbor_count(),
        routers: extra.router_count(),
        alerts: alerts::collect(snapshot, history, cfg),
    }
}
