mod networks;
mod processes;
mod routes;

use xtop_addon_api::model::SwapInfo;
use xtop_addon_api::model::{CpuInfo, MemoryInfo, SystemDetails, SystemInfo, SystemSnapshot};

pub(crate) fn sample_snapshot(rx_packets: u64) -> SystemSnapshot {
    SystemSnapshot {
        cpus: vec![CpuInfo::default()],
        memory: MemoryInfo::default(),
        swap: SwapInfo::default(),
        networks: networks::networks(rx_packets),
        processes: processes::processes(),
        sys_info: SystemInfo::default(),
        details: SystemDetails {
            networks: networks::details(),
            routes: routes::routes(),
            dns_servers: routes::dns_servers(),
            processes: processes::process_details(),
            ..SystemDetails::default()
        },
        ..SystemSnapshot::default()
    }
}
