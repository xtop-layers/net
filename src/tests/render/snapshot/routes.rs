use xtop_addon_api::model::RouteInfo;

pub(super) fn routes() -> Vec<RouteInfo> {
    vec![
        RouteInfo {
            destination: "default".into(),
            gateway: "192.168.1.1".into(),
            interface: "eth0".into(),
            metric: Some(100),
            prefix_length: Some(0),
            flags: 0x3,
        },
        RouteInfo {
            destination: "192.168.1.0".into(),
            gateway: "0.0.0.0".into(),
            interface: "eth0".into(),
            metric: Some(100),
            prefix_length: Some(24),
            flags: 0x1,
        },
        RouteInfo {
            destination: "::".into(),
            gateway: "fe80::1".into(),
            interface: "eth0".into(),
            metric: Some(200),
            prefix_length: Some(0),
            flags: 0x3,
        },
    ]
}

pub(super) fn dns_servers() -> Vec<String> {
    vec![
        "1.1.1.1".into(),
        "9.9.9.9".into(),
        "192.168.1.1".into(),
        "1.1.1.1".into(),
        "2001:4860:4860::8888".into(),
    ]
}
