use xtop_addon_api::model::NetworkDetails;

use super::super::config::Config;

/// Returns the weak signal label when the interface is below the configured
/// dBm threshold or the fixed quality floor.
pub(crate) fn weak_wifi(detail: &NetworkDetails, cfg: &Config) -> Option<String> {
    let wireless = detail.wireless.as_ref()?;
    if let Some(signal) = wireless.signal_dbm {
        if signal < cfg.weak_wifi_dbm {
            return Some(format!("{signal} dBm"));
        }
    }
    if let Some(quality) = wireless.link_quality {
        if quality < 30 {
            return Some(format!("q{quality}%"));
        }
    }
    None
}
