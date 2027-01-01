use xtop_addon_api::model::{NetworkDetails, NetworkInfo, WirelessInfo};

pub(super) fn networks(rx_packets: u64) -> Vec<NetworkInfo> {
    vec![
        NetworkInfo {
            name: "eth0".into(),
            received: 10_000,
            transmitted: 5_000,
            rx_speed: 2048.0,
            tx_speed: 1024.0,
            ip: vec!["192.168.1.10/24".into(), "fe80::1/64".into()],
            rx_packets,
            tx_packets: rx_packets / 2,
            rx_errors: 1,
            tx_errors: 2,
            rx_dropped: 3,
            tx_dropped: 4,
            multicast_rx: 8,
            multicast_tx: 4,
            collisions: 2,
            mtu: 1500,
            link_speed_bps: Some(1_000_000_000),
        },
        NetworkInfo {
            name: "wlan0".into(),
            received: 2_000,
            transmitted: 1_000,
            rx_speed: 512.0,
            tx_speed: 256.0,
            ip: vec!["10.0.0.5/24".into()],
            rx_packets: 100,
            tx_packets: 50,
            ..NetworkInfo::default()
        },
    ]
}

pub(super) fn details() -> Vec<NetworkDetails> {
    vec![
        NetworkDetails {
            name: "eth0".into(),
            mac: "aa:bb:cc:dd:ee:ff".into(),
            operational_state: "Up".into(),
            carrier: Some(true),
            duplex: Some("Full".into()),
            carrier_changes: Some(2),
            ..NetworkDetails::default()
        },
        NetworkDetails {
            name: "wlan0".into(),
            mac: "11:22:33:44:55:66".into(),
            operational_state: "Up".into(),
            carrier: Some(true),
            duplex: Some("Full".into()),
            carrier_changes: Some(1),
            wireless: Some(WirelessInfo {
                ssid: Some("LabNet".into()),
                signal_dbm: Some(-50),
                link_quality: Some(85),
                frequency_mhz: Some(5200),
            }),
        },
    ]
}
