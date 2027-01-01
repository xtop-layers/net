use crate::render::alerts;
use crate::render::config::Config;
use crate::render::history::History;

use super::super::snapshot::sample_snapshot;

#[test]
fn alerts_cover_carrier_route_dns_wifi_errors_and_saturation() {
    let mut snapshot = sample_snapshot(100);
    snapshot.details.networks[0].carrier = Some(false);
    snapshot.networks[0].rx_speed = 200.0;
    snapshot.networks[0].link_speed_bps = Some(1000);
    if let Some(wireless) = snapshot.details.networks[1].wireless.as_mut() {
        wireless.signal_dbm = Some(-80);
    }
    snapshot.details.dns_servers.clear();
    snapshot.details.routes[0].destination = "192.168.2.0".into();
    snapshot.details.routes[0].prefix_length = Some(24);
    snapshot.details.routes.remove(2);
    let mut history = History::new();
    history.last_rx_error_rate = 2.0;
    let found = alerts::collect(&snapshot, &history, &Config::default());
    for needle in [
        "eth0: no carrier",
        "no default route",
        "no DNS servers",
        "wlan0: weak Wi-Fi (-80 dBm)",
        "eth0: link saturated",
        "errors/drops rising",
    ] {
        assert!(
            found.iter().any(|alert| alert.contains(needle)),
            "missing {needle} in {found:?}"
        );
    }
}
