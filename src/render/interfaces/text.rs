//! Text helpers for interface rows.

use std::collections::HashMap;

use xtop_addon_api::model::{NetworkDetails, NetworkInfo};

use super::super::format;
pub(super) use super::super::widgets::{cell, col};

pub(super) fn state_text(detail: Option<&NetworkDetails>) -> String {
    match detail {
        Some(detail) if !detail.operational_state.is_empty() => detail.operational_state.clone(),
        Some(detail) => match detail.carrier {
            Some(true) => "Up".to_string(),
            Some(false) => "Down".to_string(),
            None => "-".to_string(),
        },
        None => "-".to_string(),
    }
}

pub(super) fn ip_text(net: &NetworkInfo) -> String {
    if net.ip.is_empty() {
        "-".to_string()
    } else {
        net.ip.join(", ")
    }
}

pub(super) fn link_text(
    net: &NetworkInfo,
    detail: Option<&NetworkDetails>,
    _details: &HashMap<&str, &NetworkDetails>,
) -> String {
    if let Some(detail) = detail {
        if let Some(wireless) = &detail.wireless {
            if let Some(ssid) = &wireless.ssid {
                let signal = wireless
                    .signal_dbm
                    .map(|signal| format!(" {signal}dBm"))
                    .unwrap_or_default();
                return format!("wifi {ssid}{signal}");
            }
        }
    }
    let mut parts = Vec::new();
    if let Some(speed) = net.link_speed_bps {
        parts.push(format::link_speed(speed));
    }
    if let Some(detail) = detail {
        if let Some(duplex) = &detail.duplex {
            parts.push(duplex.clone());
        }
    }
    if net.mtu > 0 {
        parts.push(format!("mtu {}", net.mtu));
    }
    if parts.is_empty() {
        "-".to_string()
    } else {
        parts.join(" ")
    }
}

pub(super) fn errors(net: &NetworkInfo) -> u64 {
    net.rx_errors + net.tx_errors + net.rx_dropped + net.tx_dropped
}
