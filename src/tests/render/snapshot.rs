use xtop_addon_api::model::{
    CpuInfo, MemoryInfo, NetworkDetails, NetworkInfo, ProcessDetails, ProcessInfo, RouteInfo,
    SwapInfo, SystemDetails, SystemInfo, SystemSnapshot, WirelessInfo,
};

pub(crate) fn sample_snapshot(rx_packets: u64) -> SystemSnapshot {
    SystemSnapshot {
        cpus: vec![CpuInfo::default()],
        memory: MemoryInfo::default(),
        swap: SwapInfo::default(),
        networks: vec![
            NetworkInfo {
                name: "eth0".into(),
                received: 10_000,
                transmitted: 5_000,
                rx_speed: 2048.0,
                tx_speed: 1024.0,
                ip: vec!["192.168.1.10/24".into()],
                rx_packets,
                tx_packets: rx_packets / 2,
                rx_errors: 1,
                tx_errors: 2,
                rx_dropped: 3,
                tx_dropped: 4,
                mtu: 1500,
                link_speed_bps: Some(1_000_000_000),
                ..NetworkInfo::default()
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
        ],
        processes: vec![ProcessInfo {
            pid: 123,
            name: "curl".into(),
            cpu_usage: 1.0,
            memory: 1024,
            user_id: Some("1000".into()),
            state: "Sleeping".into(),
            cmd: "curl".into(),
            ..ProcessInfo::default()
        }],
        sys_info: SystemInfo::default(),
        details: SystemDetails {
            networks: vec![
                NetworkDetails {
                    name: "eth0".into(),
                    mac: "aa:bb:cc:dd:ee:ff".into(),
                    operational_state: "Up".into(),
                    carrier: Some(true),
                    duplex: Some("Full".into()),
                    ..NetworkDetails::default()
                },
                NetworkDetails {
                    name: "wlan0".into(),
                    mac: "11:22:33:44:55:66".into(),
                    wireless: Some(WirelessInfo {
                        ssid: Some("LabNet".into()),
                        signal_dbm: Some(-50),
                        link_quality: Some(85),
                        frequency_mhz: Some(5200),
                    }),
                    ..NetworkDetails::default()
                },
            ],
            routes: vec![RouteInfo {
                destination: "default".into(),
                gateway: "192.168.1.1".into(),
                interface: "eth0".into(),
                metric: Some(100),
                prefix_length: Some(0),
                flags: 0,
            }],
            dns_servers: vec!["1.1.1.1".into(), "9.9.9.9".into()],
            processes: vec![ProcessDetails {
                pid: 123,
                network_rx_bytes: Some(4096),
                network_tx_bytes: Some(2048),
                ..ProcessDetails::default()
            }],
            ..SystemDetails::default()
        },
        ..SystemSnapshot::default()
    }
}
