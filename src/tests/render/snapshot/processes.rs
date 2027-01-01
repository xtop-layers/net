use xtop_addon_api::model::{ProcessDetails, ProcessInfo};

pub(super) fn processes() -> Vec<ProcessInfo> {
    vec![ProcessInfo {
        pid: 123,
        name: "curl".into(),
        cpu_usage: 1.0,
        memory: 1024,
        user_id: Some("1000".into()),
        state: "Sleeping".into(),
        cmd: "curl".into(),
        cmd_full: vec!["curl".into(), "https://example.test".into()],
        ..ProcessInfo::default()
    }]
}

pub(super) fn process_details() -> Vec<ProcessDetails> {
    vec![ProcessDetails {
        pid: 123,
        network_rx_bytes: Some(4096),
        network_tx_bytes: Some(2048),
        ..ProcessDetails::default()
    }]
}
